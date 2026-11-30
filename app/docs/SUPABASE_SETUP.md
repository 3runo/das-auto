# 🚗 Das Auto — Supabase Setup Guide

## ✅ What You Have

Your app already has everything configured for Supabase integration:

- **`.env` file** with your Supabase credentials (URL, anon key, service role)
- **Migration SQL** ready to deploy (`app/migrations/001_initial_schema.sql`)
- **Dioxus app** with authentication and data models defined

## 📦 Step 1: Install Supabase Dependencies

```bash
cd app
cargo add supabase@2.6 --features "auth,storage,realtime"
cargo add dotenv
cargo add tokio --features full
cargo add reqwest
```

Or edit `app/Cargo.toml` to include these dependencies (already done).

## 🗄️ Step 2: Deploy Database Schema

Run the migration SQL in your Supabase SQL Editor:

```bash
cat app/migrations/001_initial_schema.sql | \
  supabase db push    # or copy-paste directly into Supabase SQL Editor
```

**Tables created:**

- ✅ `users` - extends auth.users (GoTrue)
- ✅ `vehicles` - vehicle registry with RLS policies
- ✅ `expenses` - expense tracking (linked to vehicles)
- ✅ `vehicle_cache` - offline access caching
- ✅ `documents` - uploaded files reference
- ✅ `parts` - parts inventory
- ✅ `profiles` - user settings

**RLS Policies enabled:**

- Users can only see/modify their own data
- Expenses and vehicles are scoped to user_id
- Automatic soft-delete support

## 🔐 Step 3: Configure Environment Variables

Your `.env` file (already in `app/`) should contain:

```bash
SUPABASE_URL=https://your-project.supabase.co
SUPABASE_ANON_KEY=your-anon-key
SUPABASE_SERVICE_ROLE_KEY=your-service-role-key
SUPABASE_PUBLISHABLE_KEY=your-browser-client-key
```

Then build:

```bash
cargo build --release --target wasm32-unknown-unknown  # for web
# or
cargo build --release                                    # for mobile/desktop
```

## 🌐 Step 4: Build and Deploy

### Web (Development)

```bash
cd app
npm install
npm run dev       # Vite dev server with hot reload
```

### Production Build

```bash
npm run build     # creates dist/
# Copy dist/ to your hosting or use S3
```

## 📱 Features Ready

✅ **Authentication** via Supabase GoTrue (email/password, OAuth)
✅ **Real-time subscriptions** - live updates for expenses/vehicles
✅ **File storage** via Supabase Storage
✅ **Offline-first** caching with vehicle_cache table
✅ **Mobile-responsive** Tailwind CSS styling

## 🚀 Quick Start Commands

```bash
# Setup local environment
cp app/.env.example app/.env
nano app/.env  # fill in your Supabase credentials

# Install dependencies
cd app && cargo add dotenv tokio reqwest supabase@2.6

# Build for web
npm install && npm run build

# Deploy migrations to Supabase
supabase migration up --from-file=app/migrations/001_initial_schema.sql
```

## 📚 Next Steps

1. **Fill in `.env`** with your actual Supabase credentials from dashboard
2. **Deploy SQL schema** to your production Supabase project
3. **Test authentication** flow (email/password sign-in)
4. **Create first vehicle** through the wizard
5. **Add expenses** for tracking

## 🔧 Troubleshooting

- **"Supabase não configurado"** banner appears until `.env` is set
- Build fails? Ensure `SUPABASE_URL` and `SUPABASE_PUBLISHABLE_KEY` are in `.env` (the code reads those two; `SUPABASE_ANON_KEY` is the legacy name it does not read)
- RLS denials? Check user_id matches between auth.users and vehicles tables

---

**For detailed Supabase docs:** <https://supabase.com/docs/guides/auth/getting-started>
