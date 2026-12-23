-- YT Wave Music — Production Supabase Schema (Secured with RLS + SECURITY DEFINER RPCs)

-- 1. Public profiles (NO device_secret exposed)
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

-- Lock down all direct writes and private tables
revoke all on table public.profile_secrets from public, anon, authenticated;
revoke all on table public.pro_licenses from public, anon, authenticated;
revoke all on table public.shopier_orders from public, anon, authenticated;

revoke insert, update, delete on table public.profiles from public, anon, authenticated;
revoke insert, update, delete on table public.friendships from public, anon, authenticated;

-- Public read-only access to non-secret profile columns
revoke select on table public.profiles from public, anon, authenticated;
grant select (id, nick, current_title, current_artist, current_art, video_id, position_sec, duration_sec, is_playing, share_activity, updated_at)
  on table public.profiles to anon, authenticated;

-- Policies for read-only public tables
create policy profiles_public_select on public.profiles for select using (true);
create policy friendships_public_select on public.friendships for select using (true);

-- Note: See migrations create_pro_licenses, add_listen_along_fields, create_profile_secrets_and_rpcs,
-- lock_down_public_write_policies, and create_shopier_orders for full RPC definitions.
