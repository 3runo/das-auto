-- Enable UUID extension
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Users table (extends Supabase auth.users)
CREATE TABLE users (
    id UUID PRIMARY KEY REFERENCES auth.users(id) ON DELETE CASCADE,
    email TEXT NOT NULL UNIQUE,
    full_name TEXT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT TIMEZONE('utc', NOW()),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT TIMEZONE('utc', NOW())
);

-- Function to handle user creation triggers
CREATE OR REPLACE FUNCTION public.handle_new_user()
RETURNS TRIGGER AS $$
BEGIN
    INSERT INTO users (id, email, full_name)
    VALUES (
        NEW.id,
        NEW.email,
        COALESCE(NEW.raw_user_meta_data->>'full_name', NULL)
    );
    RETURN NEW;
END;
$$ LANGUAGE plpgsql SECURITY DEFINER;

-- Trigger for new user creation
CREATE TRIGGER on_auth_user_created
    AFTER INSERT ON auth.users
    FOR EACH ROW
    EXECUTE FUNCTION public.handle_new_user();

-- Profiles table
CREATE TABLE profiles (
    user_id UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    avatar_url TEXT,
    notification_email BOOLEAN DEFAULT TRUE,
    theme TEXT DEFAULT 'dark',
    last_active_at TIMESTAMP WITH TIME ZONE DEFAULT TIMEZONE('utc', NOW())
);

-- Insert default profile for each user on creation
CREATE TRIGGER on_user_create_profile
    AFTER INSERT ON auth.users
    FOR EACH ROW
    EXECUTE FUNCTION $$
        BEGIN
            INSERT INTO profiles (user_id, avatar_url, notification_email, theme)
            VALUES (
                NEW.id,
                COALESCE(NEW.raw_user_meta_data->>'avatar_url', NULL),
                TRUE,
                'dark'
            );
        END;
    $$ LANGUAGE plpgsql SECURITY DEFINER;

-- Vehicles table
CREATE TABLE vehicles (
    user_id uuid not null references auth.users,
    make        text not null,           -- e.g. "Volkswagen"
    model       text not null,           -- e.g. "Gol"
    version     text,                    -- e.g. "1.6 MSI" (optional, free text)
    year        int  not null check (year between 1950 and 2030),
    plate       text not null,          -- normalized uppercase, no spaces (7 chars max, AB12C34)
    renavam     text,                    -- optional, 11 digits
    fuel_type   text not null default 'gasoline'
                check (fuel_type in ('gasoline','ethanol','flex','diesel','hybrid','electric')),
    state_uo    text not null default 'SP' -- UF of registration (2 chars), drives Detran deep-link
);

create unique index vehicles_plate_user_idx on vehicles (user_id, plate, year);

-- Expenses table
CREATE TABLE expenses (
    vehicle_id uuid not null references vehicles on delete cascade,
    user_id    uuid not null references auth.users,
    category   text not null check (category in
                ('fuel','maintenance','insurance','tax','tire','fine','other')),
    title      text not null,           -- e.g. "Troca de óleo"
    amount_cents bigint not null check (amount_cents >= 0),  -- BRL centavos
    occurred_on date not null,
    odometer_km int,                    -- optional, 0..3_000_000
    location   text,                    -- optional free text (shop name)
    notes      text,
    deleted_at timestamptz              -- soft delete
);

create index expenses_vehicle_month_idx on expenses (vehicle_id, occurred_on);

-- Documents table
CREATE TABLE documents (
    vehicle_id uuid not null references vehicles on delete cascade,
    user_id    uuid not null references auth.users,
    name       text not null,           -- e.g. "CRLV 2025"
    doc_type   text not null check (doc_type in
                ('crlv','insurance','registration','warranty','other')),
    storage_path text not null,         -- path in private Supabase Storage bucket
    valid_until date,                   -- nullable; drives expiry chip
    valid_from  date,
    deleted_at timestamptz
);

-- Deadlines (the user's known dates: IPVA, licenciamento, insurance renewal, inspection)
CREATE TABLE deadlines (
    vehicle_id uuid not null references vehicles on delete cascade,
    user_id    uuid not null references auth.users,
    kind       text not null check (kind in ('ipva','licensing','insurance','inspection','other')),
    label      text not null,           -- e.g. "IPVA 2026"
    due_on     date not null,
    paid       bool not null default false,
    deep_link  text,                    -- URL to the official Detran page (prefilled, user-adjustable)
    deleted_at timestamptz
);

-- Parts/saved_parts_searches (saved comparisons)
CREATE TABLE saved_parts_searches (
    vehicle_id uuid not null references vehicles on delete cascade,
    user_id    uuid not null references auth.users,
    query      text not null,           -- the search query that was run
    snapshot   jsonb not null           -- cached top results at time of save
);

-- Row Level Security (RLS)
ALTER TABLE vehicles ENABLE ROW LEVEL SECURITY;
CREATE POLICY "Users can view own vehicles" ON vehicles FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY "Users can insert own vehicles" ON vehicles FOR INSERT WITH CHECK (auth.uid() = user_id);
CREATE POLICY "Users can update own vehicles" ON vehicles FOR UPDATE USING (auth.uid() = user_id);
CREATE POLICY "Users can delete own vehicles" ON vehicles FOR DELETE USING (auth.uid() = user_id);

ALTER TABLE expenses ENABLE ROW LEVEL SECURITY;
CREATE POLICY "Users can view own expenses" ON expenses FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY "Users can insert own expenses" ON expenses FOR INSERT WITH CHECK (auth.uid() = user_id);
CREATE POLICY "Users can update own expenses" ON expenses FOR UPDATE USING (auth.uid() = user_id);
CREATE POLICY "Users can delete own expenses" ON expenses FOR DELETE USING (auth.uid() = user_id);

ALTER TABLE documents ENABLE ROW LEVEL SECURITY;
CREATE POLICY "Users can view own documents" ON documents FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY "Users can insert own documents" ON documents FOR INSERT WITH CHECK (auth.uid() = user_id);

ALTER TABLE deadlines ENABLE ROW LEVEL SECURITY;
CREATE POLICY "Users can view own deadlines" ON deadlines FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY "Users can insert own deadlines" ON deadlines FOR INSERT WITH CHECK (auth.uid() = user_id);

ALTER TABLE saved_parts_searches ENABLE ROW LEVEL SECURITY;
CREATE POLICY "Users can view own saved_parts_searches" ON saved_parts_searches FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY "Users can insert own saved_parts_searches" ON saved_parts_searches FOR INSERT WITH CHECK (auth.uid() = user_id);

ALTER TABLE users ENABLE ROW LEVEL SECURITY;
CREATE POLICY "Users can view own user_profile" ON users FOR SELECT USING (auth.uid() = id);
CREATE POLICY "Users can update own user_profile" ON users FOR UPDATE USING (auth.uid() = id);

ALTER TABLE profiles ENABLE ROW LEVEL SECURITY;
CREATE POLICY "Users can view own profile" ON profiles FOR SELECT USING (auth.uid() = user_id);
CREATE POLICY "Users can update own profile" ON profiles FOR UPDATE USING (auth.uid() = user_id);

-- Storage buckets
INSERT INTO storage.buckets (id, name, public) VALUES 
    ('documents', 'documentos', false),
    ('uploads', 'uploads', true);
