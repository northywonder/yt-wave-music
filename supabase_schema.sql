-- YT Music Wave — Friends Activity Backend Schema (Supabase / PostgreSQL)
-- Copy and paste this entire file into your Supabase project's SQL Editor and click Run.

-- 1. User Profiles (unique @nick + live now playing state)
create table if not exists public.profiles (
  id uuid primary key default gen_random_uuid(),
  device_secret text not null,
  nick text not null unique check (nick ~ '^[a-z0-9_]{3,24}$'),
  current_title text default '',
  current_artist text default '',
  current_art text default '',
  is_playing boolean default false,
  share_activity boolean default true,
  updated_at timestamptz default now()
);

-- 2. Friendships (pending / accepted)
create table if not exists public.friendships (
  id uuid primary key default gen_random_uuid(),
  requester_nick text not null references public.profiles(nick) on delete cascade,
  addressee_nick text not null references public.profiles(nick) on delete cascade,
  status text not null default 'pending' check (status in ('pending', 'accepted')),
  created_at timestamptz default now(),
  unique (requester_nick, addressee_nick)
);

-- 3. Enable Row Level Security (RLS)
alter table public.profiles enable row level security;
alter table public.friendships enable row level security;

-- Basic read/write policies (adjust for stricter auth when scaling publicly)
create policy "profiles_select_all" on public.profiles for select using (true);
create policy "profiles_insert_all" on public.profiles for insert with check (true);
create policy "profiles_update_all" on public.profiles for update using (true);

create policy "friendships_select_all" on public.friendships for select using (true);
create policy "friendships_insert_all" on public.friendships for insert with check (true);
create policy "friendships_update_all" on public.friendships for update using (true);
create policy "friendships_delete_all" on public.friendships for delete using (true);

-- Helpful index for fast friend lookups
create index if not exists idx_friendships_req on public.friendships(requester_nick);
create index if not exists idx_friendships_add on public.friendships(addressee_nick);
