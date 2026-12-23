-- YT Wave Music — Production Supabase Schema (Secured with RLS + SECURITY DEFINER RPCs)

-- 1. Public profiles (NO device_secret column)
create table if not exists public.profiles (
  id uuid primary key default gen_random_uuid(),
  nick text not null unique,
  current_title text not null default '',
  current_artist text not null default '',
  current_art text not null default '',
  video_id text not null default '',
  position_sec integer not null default 0,
  duration_sec integer not null default 0,
  is_playing boolean not null default false,
  share_activity boolean not null default true,
  updated_at timestamptz not null default now()
);

-- 2. Private secrets table (unreachable from anon/authenticated)
create table if not exists public.profile_secrets (
  nick text primary key references public.profiles(nick) on delete cascade,
  device_secret text not null,
  created_at timestamptz not null default now()
);

-- 3. Friendships (read-only publicly; writes strictly via secret-verified RPCs)
create table if not exists public.friendships (
  id uuid primary key default gen_random_uuid(),
  requester_nick text not null references public.profiles(nick) on delete cascade,
  addressee_nick text not null references public.profiles(nick) on delete cascade,
  status text not null default 'pending' check (status in ('pending', 'accepted')),
  created_at timestamptz not null default now(),
  unique (requester_nick, addressee_nick)
);

-- 4. Pro licenses (unreachable directly; verified strictly via RPCs)
create table if not exists public.pro_licenses (
  id uuid primary key default gen_random_uuid(),
  license_key text not null unique,
  note text not null default '',
  max_activations integer not null default 1 check (max_activations >= 1),
  activated_devices jsonb not null default '[]'::jsonb,
  is_active boolean not null default true,
  is_comp boolean not null default false,
  created_at timestamptz not null default now(),
  activated_at timestamptz
);

-- 5. Shopier orders (service role / Edge Function only)
create table if not exists public.shopier_orders (
  order_id text primary key,
  buyer_email text not null default '',
  buyer_name text not null default '',
  product_id text not null default '',
  license_key text not null,
  email_sent boolean not null default false,
  created_at timestamptz not null default now()
);

alter table public.profiles enable row level security;
alter table public.profile_secrets enable row level security;
alter table public.friendships enable row level security;
alter table public.pro_licenses enable row level security;
alter table public.shopier_orders enable row level security;

revoke all on table public.profile_secrets from public, anon, authenticated;
revoke all on table public.pro_licenses from public, anon, authenticated;
revoke all on table public.shopier_orders from public, anon, authenticated;
revoke insert, update, delete on table public.profiles from public, anon, authenticated;
revoke insert, update, delete on table public.friendships from public, anon, authenticated;

revoke select on table public.profiles from public, anon, authenticated;
grant select (id, nick, current_title, current_artist, current_art, video_id, position_sec, duration_sec, is_playing, share_activity, updated_at)
  on table public.profiles to anon, authenticated;

drop policy if exists profiles_public_select on public.profiles;
drop policy if exists friendships_public_select on public.friendships;
create policy profiles_public_select on public.profiles for select using (true);
create policy friendships_public_select on public.friendships for select using (true);

-- =====================================================================
-- Friends RPCs (server-verified device_secret via public.profile_secrets)
-- =====================================================================
create or replace function public.create_profile(
  p_nick text,
  p_secret text,
  p_share boolean default true
)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  v_nick text := lower(btrim(coalesce(p_nick, '')));
  v_secret text := btrim(coalesce(p_secret, ''));
begin
  if length(v_nick) < 3 or length(v_nick) > 24 or v_nick !~ '^[a-z0-9_]+$' or length(v_secret) < 12 then
    return jsonb_build_object('ok', false, 'error', 'invalid_input');
  end if;
  if exists (select 1 from public.profiles where nick = v_nick) then
    return jsonb_build_object('ok', false, 'error', 'taken');
  end if;
  insert into public.profiles (nick, share_activity, updated_at)
  values (v_nick, coalesce(p_share, true), now());
  insert into public.profile_secrets (nick, device_secret)
  values (v_nick, v_secret);
  return jsonb_build_object('ok', true, 'nick', v_nick);
end;
$$;

create or replace function public.update_presence(
  p_nick text,
  p_secret text,
  p_title text default '',
  p_artist text default '',
  p_art text default '',
  p_video_id text default '',
  p_pos integer default 0,
  p_dur integer default 0,
  p_playing boolean default false,
  p_share boolean default true,
  p_offline boolean default false
)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  v_nick text := lower(btrim(coalesce(p_nick, '')));
  v_secret text := btrim(coalesce(p_secret, ''));
begin
  if not exists (
    select 1 from public.profile_secrets
    where nick = v_nick and device_secret = v_secret
  ) then
    return jsonb_build_object('ok', false, 'error', 'unauthorized');
  end if;
  if p_offline then
    update public.profiles
    set is_playing = false,
        updated_at = '1970-01-01T00:00:00Z'::timestamptz
    where nick = v_nick;
  else
    update public.profiles
    set current_title = case when p_share then left(coalesce(p_title, ''), 300) else '' end,
        current_artist = case when p_share then left(coalesce(p_artist, ''), 300) else '' end,
        current_art = case
          when p_share
            and length(coalesce(p_art, '')) <= 500
            and coalesce(p_art, '') ~ '^https://([a-z0-9-]+\.)*(googleusercontent\.com|ytimg\.com|ggpht\.com)/'
          then p_art
          else ''
        end,
        video_id = case when p_share then left(coalesce(p_video_id, ''), 20) else '' end,
        position_sec = case when p_share then greatest(0, coalesce(p_pos, 0)) else 0 end,
        duration_sec = case when p_share then greatest(0, coalesce(p_dur, 0)) else 0 end,
        is_playing = case when p_share then coalesce(p_playing, false) else false end,
        share_activity = coalesce(p_share, true),
        updated_at = now()
    where nick = v_nick;
  end if;
  return jsonb_build_object('ok', true);
end;
$$;

create or replace function public.send_friend_request(
  p_nick text,
  p_secret text,
  p_target text
)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  v_nick text := lower(btrim(coalesce(p_nick, '')));
  v_secret text := btrim(coalesce(p_secret, ''));
  v_target text := lower(btrim(coalesce(p_target, '')));
begin
  if not exists (
    select 1 from public.profile_secrets
    where nick = v_nick and device_secret = v_secret
  ) then
    return jsonb_build_object('ok', false, 'error', 'unauthorized');
  end if;
  if v_target = '' or v_target = v_nick then
    return jsonb_build_object('ok', false, 'error', 'invalid_target');
  end if;
  if not exists (select 1 from public.profiles where nick = v_target) then
    return jsonb_build_object('ok', false, 'error', 'not_found');
  end if;
  if exists (
    select 1 from public.friendships
    where (requester_nick = v_nick and addressee_nick = v_target)
       or (requester_nick = v_target and addressee_nick = v_nick)
  ) then
    return jsonb_build_object('ok', false, 'error', 'already_exists');
  end if;
  insert into public.friendships (requester_nick, addressee_nick, status)
  values (v_nick, v_target, 'pending');
  return jsonb_build_object('ok', true);
end;
$$;

create or replace function public.respond_friend_request(
  p_nick text,
  p_secret text,
  p_id uuid,
  p_accept boolean
)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  v_nick text := lower(btrim(coalesce(p_nick, '')));
  v_secret text := btrim(coalesce(p_secret, ''));
begin
  if not exists (
    select 1 from public.profile_secrets
    where nick = v_nick and device_secret = v_secret
  ) then
    return jsonb_build_object('ok', false, 'error', 'unauthorized');
  end if;
  if p_accept then
    update public.friendships
    set status = 'accepted'
    where id = p_id and addressee_nick = v_nick and status = 'pending';
  else
    delete from public.friendships
    where id = p_id and (addressee_nick = v_nick or requester_nick = v_nick);
  end if;
  return jsonb_build_object('ok', true);
end;
$$;

create or replace function public.delete_friendship(
  p_nick text,
  p_secret text,
  p_id uuid
)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  v_nick text := lower(btrim(coalesce(p_nick, '')));
  v_secret text := btrim(coalesce(p_secret, ''));
begin
  if not exists (
    select 1 from public.profile_secrets
    where nick = v_nick and device_secret = v_secret
  ) then
    return jsonb_build_object('ok', false, 'error', 'unauthorized');
  end if;
  delete from public.friendships
  where id = p_id and (requester_nick = v_nick or addressee_nick = v_nick);
  return jsonb_build_object('ok', true);
end;
$$;

revoke all on function public.create_profile(text, text, boolean) from public;
revoke all on function public.update_presence(text, text, text, text, text, text, integer, integer, boolean, boolean, boolean) from public;
revoke all on function public.send_friend_request(text, text, text) from public;
revoke all on function public.respond_friend_request(text, text, uuid, boolean) from public;
revoke all on function public.delete_friendship(text, text, uuid) from public;

grant execute on function public.create_profile(text, text, boolean) to anon, authenticated;
grant execute on function public.update_presence(text, text, text, text, text, text, integer, integer, boolean, boolean, boolean) to anon, authenticated;
grant execute on function public.send_friend_request(text, text, text) to anon, authenticated;
grant execute on function public.respond_friend_request(text, text, uuid, boolean) to anon, authenticated;
grant execute on function public.delete_friendship(text, text, uuid) to anon, authenticated;

-- =====================================================================
-- Pro License RPCs
-- =====================================================================
create or replace function public.activate_pro_license(p_key text, p_device_id text)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  v_key text := upper(btrim(coalesce(p_key, '')));
  v_dev text := btrim(coalesce(p_device_id, ''));
  v_row public.pro_licenses%rowtype;
begin
  if v_key = '' or v_dev = '' then
    return jsonb_build_object('ok', false, 'error', 'invalid_input');
  end if;
  select * into v_row from public.pro_licenses where license_key = v_key for update;
  if not found then
    return jsonb_build_object('ok', false, 'error', 'not_found');
  end if;
  if not v_row.is_active then
    return jsonb_build_object('ok', false, 'error', 'revoked');
  end if;
  if v_row.activated_devices ? v_dev then
    return jsonb_build_object('ok', true, 'status', 'already_active', 'is_comp', v_row.is_comp);
  end if;
  if jsonb_array_length(v_row.activated_devices) >= v_row.max_activations then
    return jsonb_build_object('ok', false, 'error', 'max_activations_reached');
  end if;
  update public.pro_licenses
  set activated_devices = activated_devices || to_jsonb(v_dev),
      activated_at = coalesce(activated_at, now())
  where id = v_row.id;
  return jsonb_build_object('ok', true, 'status', 'activated', 'is_comp', v_row.is_comp);
end;
$$;

create or replace function public.verify_pro_license(p_key text, p_device_id text)
returns jsonb
language plpgsql
security definer
set search_path = ''
as $$
declare
  v_key text := upper(btrim(coalesce(p_key, '')));
  v_dev text := btrim(coalesce(p_device_id, ''));
  v_row public.pro_licenses%rowtype;
begin
  if v_key = '' or v_dev = '' then
    return jsonb_build_object('ok', true, 'valid', false);
  end if;
  select * into v_row from public.pro_licenses where license_key = v_key;
  if not found or not v_row.is_active then
    return jsonb_build_object('ok', true, 'valid', false);
  end if;
  return jsonb_build_object('ok', true, 'valid', (v_row.activated_devices ? v_dev), 'is_comp', v_row.is_comp);
end;
$$;

revoke all on function public.activate_pro_license(text, text) from public;
revoke all on function public.verify_pro_license(text, text) from public;
grant execute on function public.activate_pro_license(text, text) to anon, authenticated;
grant execute on function public.verify_pro_license(text, text) to anon, authenticated;
