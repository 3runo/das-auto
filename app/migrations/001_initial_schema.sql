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

-- Vehicles table with RLS (Row Level Security)
CREATE TABLE vehicles (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    make TEXT NOT NULL,
    model TEXT NOT NULL,
    version TEXT,
    year INTEGER CHECK (year BETWEEN 1900 AND 2100),
    fuel_type TEXT NOT NULL CHECK (fuel_type IN ('Gasolina', 'Diesel', 'Flex', 'Eletro')),
    plate TEXT NOT NULL,
    state_uo TEXT NOT NULL,
    renavam TEXT UNIQUE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT TIMEZONE('utc', NOW()),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT TIMEZONE('utc', NOW())
);

-- Expenses table (linked to vehicles)
CREATE TABLE expenses (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    vehicle_id UUID NOT NULL REFERENCES vehicles(id) ON DELETE CASCADE,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    category TEXT NOT NULL CHECK (category IN ('Combustivel', 'Manutencao', 'Seguro', 'IPVA', 'Multas', 'Lavratura', 'Outros')),
    title TEXT NOT NULL,
    amount_cents INTEGER NOT NULL CHECK (amount_cents >= 0),
    occurred_on DATE NOT NULL,
    odometer_km INTEGER,
    location TEXT,
    notes TEXT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT TIMEZONE('utc', NOW()),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT TIMEZONE('utc', NOW()),
    deleted_at TIMESTAMP WITH TIME ZONE
);

-- Delete soft-delete expenses
CREATE TABLE expenses_ (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    vehicle_id UUID NOT NULL,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    category TEXT NOT NULL CHECK (category IN ('Combustivel', 'Manutencao', 'Seguro', 'IPVA', 'Multas', 'Lavratura', 'Outros')),
    title TEXT NOT NULL,
    amount_cents INTEGER NOT NULL CHECK (amount_cents >= 0),
    occurred_on DATE NOT NULL,
    odometer_km INTEGER,
    location TEXT,
    notes TEXT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT TIMEZONE('utc', NOW()),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT TIMEZONE('utc', NOW()),
    deleted_at TIMESTAMP WITH TIME ZONE
);

-- Vehicle cache (for offline access)
CREATE TABLE vehicle_cache (
    key TEXT PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    data JSONB NOT NULL,
    expires_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT TIMEZONE('utc', NOW())
);

-- Documents table
CREATE TABLE documents (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    vehicle_id UUID REFERENCES vehicles(id) ON DELETE SET NULL,
    file_name TEXT NOT NULL,
    file_size INTEGER NOT NULL,
    mime_type TEXT NOT NULL,
    storage_path TEXT NOT NULL,
    uploaded_at TIMESTAMP WITH TIME ZONE DEFAULT TIMEZONE('utc', NOW())
);

-- Parts/inventory table
CREATE TABLE parts (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    description TEXT NOT NULL,
    category TEXT,
    quantity INTEGER DEFAULT 0,
    price_cents INTEGER,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT TIMEZONE('utc', NOW()),
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT TIMEZONE('utc', NOW())
);

-- Profile settings table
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

-- Row Level Security Policies

-- Users: Only the user can update their own info
ALTER TABLE users ENABLE ROW LEVEL SECURITY;

CREATE POLICY "Users can view own profile"
    ON users FOR SELECT
    USING (auth.uid() = id);

CREATE POLICY "Users can update own profile"
    ON users FOR UPDATE
    USING (auth.uid() = id);

-- Vehicles: Users can only access their own vehicles
ALTER TABLE vehicles ENABLE ROW LEVEL SECURITY;

CREATE POLICY "Users can view own vehicles"
    ON vehicles FOR SELECT
    USING (user_id IN (SELECT id FROM users WHERE email = auth.jwt()->>'email'));

CREATE POLICY "Users can insert own vehicles"
    ON vehicles FOR INSERT
    WITH CHECK (user_id IN (SELECT id FROM users WHERE email = auth.jwt()->>'email'));

CREATE POLICY "Users can update own vehicles"
    ON vehicles FOR UPDATE
    USING (user_id IN (SELECT id FROM users WHERE email = auth.jwt()->>'email'));

CREATE POLICY "Users can delete own vehicles"
    ON vehicles FOR DELETE
    USING (user_id IN (SELECT id FROM users WHERE email = auth.jwt()->>'email'));

-- Expenses: Users can view and manage their own expenses
ALTER TABLE expenses ENABLE ROW LEVEL SECURITY;

CREATE POLICY "Users can view own expenses"
    ON expenses FOR SELECT
    USING (user_id IN (SELECT id FROM users WHERE email = auth.jwt()->>'email'));

CREATE POLICY "Users can insert own expenses"
    ON expenses FOR INSERT
    WITH CHECK (user_id IN (SELECT id FROM users WHERE email = auth.jwt()->>'email'));

CREATE POLICY "Users can update own expenses"
    ON expenses FOR UPDATE
    USING (user_id IN (SELECT id FROM users WHERE email = auth.jwt()->>'email'));

CREATE POLICY "Users can delete own expenses"
    ON expenses FOR DELETE
    USING (user_id IN (SELECT id FROM users WHERE email = auth.jwt()->>'email')
        AND deleted_at IS NULL);

-- Vehicle cache: Users can only access their own cached data
ALTER TABLE vehicle_cache ENABLE ROW LEVEL SECURITY;

CREATE POLICY "Users can view own cache"
    ON vehicle_cache FOR SELECT
    USING (user_id IN (SELECT id FROM users WHERE email = auth.jwt()->>'email'));

CREATE POLICY "Users can insert own cache"
    ON vehicle_cache FOR INSERT
    WITH CHECK (user_id IN (SELECT id FROM users WHERE email = auth.jwt()->>'email'));

-- Documents: Users can manage their own documents
ALTER TABLE documents ENABLE ROW LEVEL SECURITY;

CREATE POLICY "Users can view own documents"
    ON documents FOR SELECT
    USING (user_id IN (SELECT id FROM users WHERE email = auth.jwt()->>'email'));

CREATE POLICY "Users can insert own documents"
    ON documents FOR INSERT
    WITH CHECK (user_id IN (SELECT id FROM users WHERE email = auth.jwt()->>'email'));

-- Parts: Users can manage their own parts inventory
ALTER TABLE parts ENABLE ROW LEVEL SECURITY;

CREATE POLICY "Users can view own parts"
    ON parts FOR SELECT
    USING (user_id IN (SELECT id FROM users WHERE email = auth.jwt()->>'email'));

CREATE POLICY "Users can insert own parts"
    ON parts FOR INSERT
    WITH CHECK (user_id IN (SELECT id FROM users WHERE email = auth.jwt()->>'email'));

-- Profiles: Users can view and update their own profile settings
ALTER TABLE profiles ENABLE ROW LEVEL SECURITY;

CREATE POLICY "Users can view own profile"
    ON profiles FOR SELECT
    USING (auth.uid() = user_id);

CREATE POLICY "Users can update own profile"
    ON profiles FOR UPDATE
    USING (auth.uid() = user_id);

-- Storage bucket for documents
INSERT INTO storage.buckets (id, name, public) VALUES 
    ('documents', 'documentos', false),
    ('uploads', 'uploads', true);
