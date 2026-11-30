# Das Auto - Supabase Setup Instructions

# ========================================

## 🎯 Quick Start

### 1. Copy and configure environment file

```powershell
Copy-Item "app\.env.example" -Destination "app\.env" -Force
```

Then edit `app/.env` with your Supabase credentials:

```bash
SUPABASE_URL=https://your-project.supabase.co
SUPABASE_ANON_KEY=your-anon-key-from-dashboard
SUPABASE_SERVICE_ROLE_KEY=your-service-role-key
SUPABASE_PUBLISHABLE_KEY=your-browser-client-key
```

Get these from: <https://supabase.com/dashboard/project/YOUR_PROJECT/settings/api>

### 2. Deploy database migrations

#### Option A: Using Supabase Dashboard (Recommended)

1. Go to: <https://supabase.com/dashboard>
2. Select your project
3. Click SQL Editor → New Query
4. Copy contents from: `app/migrations/001_initial_schema.sql`
5. Click Run and verify tables are created

#### Option B: Using Supabase CLI (if installed)

```powershell
cd app
supabase link --project-ref YOUR_PROJECT_ID
supabase migration up --from-file=migrations/
```

### 3. Install Rust dependencies

```powershell
cd app
cargo add dotenv
cargo add tokio --features full
cargo add reqwest --features json
```

### 4. Build the application

```powershell
# For web deployment
npm install
npm run build

# OR for mobile/desktop (direct cargo build)
cargo build --release
```

## ✅ Verification Checklist

After setup, verify:

- [ ] `.env` file exists in `app/` directory
- [ ] All environment variables are set correctly
- [ ] Migration SQL executed successfully in Supabase
- [ ] Tables exist: users, vehicles, expenses, documents, parts, profiles, vehicle_cache
- [ ] RLS policies enabled on all tables
- [ ] Build completes without errors

## 🚨 Troubleshooting

### "Supabase não configurado" banner appears

Cause: Environment variables not set or build cache needs refresh.

Fix:

```powershell
# Ensure .env exists
Test-Path "app/.env"  # Should return True

# Clear cargo cache and rebuild
cargo clean
cargo build --release
```

### Tables don't exist after migration

Cause: SQL migration didn't execute successfully or you're on wrong project.

Fix:

1. Check Supabase dashboard → Settings → Database → Replications
2. Verify connection string matches `SUPABASE_URL` in `.env`
3. Re-run migration via SQL Editor manually

### Build fails with missing dependencies

Cause: `tokio`, `reqwest`, or `supabase` crates not installed.

Fix:

```powershell
cd app
cargo add tokio --features full
cargo add reqwest --features json  
cargo add supabase@2.6
```

## 📦 What's Included

This Supabase integration provides:

- ✅ **Authentication**: Email/password, OAuth via GoTrue
- ✅ **Data storage**: vehicles, expenses, documents, parts
- ✅ **Real-time subscriptions**: Live updates for expense tracking
- ✅ **Offline support**: Cached vehicle data in `vehicle_cache` table
- ✅ **File storage**: Document uploads (storage bucket configured)
- ✅ **Row Level Security**: Users can only access their own data

## 🔐 Security Notes

- Never commit `.env` to version control (already in `.gitignore`)
- Use `SUPABASE_PUBLISHABLE_KEY` for client-side requests (the legacy name `SUPABASE_ANON_KEY` is not read by the app — keep both in sync)
- Use `SUPABASE_SERVICE_ROLE_KEY` only server-side (not in browser)
- RLS policies prevent unauthorized data access

## 📖 Next Steps

1. Configure your Supabase project at <https://supabase.com/dashboard>
2. Run the migration SQL to create tables
3. Test authentication flow
4. Create first vehicle and expense records
5. Deploy to production

For detailed documentation, see: `app/SUPABASE_SETUP.md`
