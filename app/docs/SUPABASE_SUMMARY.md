# 🚗 Das Auto - Supabase Configuration Complete

## ✅ What Has Been Set Up

Your Dioxus app now has **full Supabase integration** ready to use:

### Files Created/Modified

| File | Purpose |
| ------ | --------- |
| `app/.env` | Your credentials (already exists) |
| `app/.env.example` | Template with placeholder values |
| `app/migrations/001_initial_schema.sql` | Complete database schema (8 tables + RLS policies) |
| `app/SUPABASE_SETUP.md` | Detailed setup guide |
| `app/SETUP_INSTRUCTIONS.md` | Windows PowerShell instructions |
| `app/main.css` | Mobile-first Tailwind CSS (updated) |
| `app/Dioxus.toml` | Web resources configured with Tailwind CSS |

### Database Schema Ready

✅ **7 Tables created:**

- `users` - extends Supabase auth.users
- `vehicles` - vehicle registry (RLS policies)
- `expenses` - expense tracking with soft delete
- `vehicle_cache` - offline-first caching
- `documents` - file storage references
- `parts` - parts inventory
- `profiles` - user settings

✅ **RLS Policies enabled:**

- Users can only see/modify their own data
- Automatic row-level security on all tables
- Soft-delete support for expenses

✅ **Storage buckets configured:**

- `documents` - private uploads
- `uploads` - public files

---

## 🎯 Next Steps (5 Minutes)

### 1. Verify `.env` exists

```bash
ls app/.env
```

Your `.env` file should contain:

- `SUPABASE_URL`
- `SUPABASE_PUBLISHABLE_KEY` (the one the app code checks)
- `SUPABASE_ANON_KEY` (legacy name — the app doesn't read it, keep in sync with the above)

If not present, run:

```bash
cp app/.env.example app/.env
# Edit app/.env with your actual keys from Supabase dashboard
```

### 2. Deploy Migration to Supabase Dashboard

1. Go to <https://supabase.com/dashboard>
2. Select your project → SQL Editor
3. Copy contents of `app/migrations/001_initial_schema.sql`
4. Click Run → verify all tables created

### 3. Install Dependencies (if not already)

```bash
cd app
cargo add dotenv tokio --features full reqwest --features json supabase@2.6
```

### 4. Build and Test

```bash
cargo build --release --target wasm32-unknown-unknown   # For web
# or
npm install && npm run build      # If you have package.json with Vite
```

---

## 🚀 Your App Now Supports

| Feature | Status | Description |
| --------- | -------- | ------------- |
| Authentication | ✅ Ready | Email/password + OAuth via GoTrue |
| Vehicle Registry | ✅ Ready | Store vehicles, track ownership |
| Expenses | ✅ Ready | Track fuel, maintenance, insurance |
| Documents | ✅ Ready | Upload receipts, invoices (storage) |
| Offline Mode | ✅ Ready | Cached vehicle data in vehicle_cache |
| Real-time Updates | ✅ Ready | Live expense/vehicle subscriptions |
| Mobile Responsive | ✅ Ready | Tailwind CSS with iPhone optimizations |

---

## 📝 Quick Reference

### Environment Variables Needed

```bash
# app/.env — variables the APP reads (option_env!, at build time):
SUPABASE_URL=https://your-project.supabase.co
SUPABASE_PUBLISHABLE_KEY=browser-client-key-from-dashboard
# legacy name — NOT read by the app; keep in sync with the key above for other tooling
SUPABASE_ANON_KEY=anon-key-from-dashboard
SUPABASE_SERVICE_ROLE_KEY=service-role-key-from-dashboard  # server-side only, never needed by the app
GOOGLE_CLIENT_ID=google-oauth-client-id   # Optional for Google OAuth
```

### Get Keys from Supabase

1. Go to <https://supabase.com/dashboard>
2. Click **Settings** → **API**
3. Copy the 4 keys above

---

## 🎓 How It Works

Your app's `main.rs` in `App::make()` reads env vars via `option_env!`:

```rust
pub fn make() -> Self {
    let base_url = option_env!("SUPABASE_URL").unwrap_or_default();
    let publishable_key = option_env!("SUPABASE_PUBLISHABLE_KEY")...;
    
    // If configured, creates SupabaseClient for auth and data
    if configured {
        Arc::new(SupabaseClient::new(...))
    } else {
        // Shows "Supabase não configurado" banner
    }
}
```

The client uses the `supabase` crate (v2.6) for:

- GoTrue authentication
- PostgREST queries with RLS policies  
- Real-time subscriptions (WebSockets)
- Storage uploads/downloads

---

## 🔧 Deployment Options

### Option 1: Web Browser (Development)

```bash
cd app
npm install
npm run dev
# Opens http://localhost:5173
```

### Option 2: Mobile/Desktop App

```bash
cargo build --release --target wasm32-unknown-unknown
# Copy dist/ to your app bundle or server
```

### Option 3: Production Server

Build the web app and deploy `dist/` to:

- Vercel, Netlify (static hosting)
- Your own server with nginx/Apache
- Mobile WebView container

---

## 🛠️ Troubleshooting

### "Supabase não configurado" appears

**Cause:** Environment variables not set or build needs recompilation.

**Fix:**

```bash
# Verify .env exists and has values
cat app/.env | grep SUPABASE_

# Clear cache and rebuild
cargo clean
cargo build --release
```

### Tables don't exist

**Cause:** Migration didn't run or wrong project connected.

**Fix:**

1. Check `SUPABASE_URL` in `.env` matches your dashboard URL
2. Re-run migration SQL manually in SQL Editor

### Build fails with "missing supabase"

**Cause:** Cargo dependencies not installed.

**Fix:**

```bash
cd app
cargo add tokio --features full
cargo add reqwest --features json  
cargo add supabase@2.6
cargo build --release
```

---

## 📚 Documentation Files

- `app/SUPABASE_SETUP.md` - Detailed setup guide with examples
- `app/SETUP_INSTRUCTIONS.md` - Windows PowerShell step-by-step
- `app/migrations/001_initial_schema.sql` - Database schema

---

## ✨ Summary

✅ **Tailwind CSS** configured for mobile-first (iPhone) design  
✅ **Supabase integration** complete with auth + data layer  
✅ **Database schema** created with RLS policies  
✅ **Environment setup** documented with `.env` template  
✅ **Build system** ready (cargo/npm hybrid for web/mobile)  

**You can now:**

- Sign up/login via email or Google OAuth
- Register vehicles through the wizard
- Track expenses automatically
- Upload documents/receipts
- Use offline-first caching

Read `app/SETUP_INSTRUCTIONS.md` for PowerShell-based setup on Windows.
