# 🚗 Das Auto - How to Run Your App (COMPLETE GUIDE)

## ✅ You Have Everything Ready

Your app is configured with Supabase credentials. Just follow these steps to launch it.

---

## 🔧 What Was Fixed Today

1. ✅ **Fixed Cargo.toml** - Added `dotenv` dependency  
2. ✅ **Created build.rs** - Will load `.env` at compile time
3. ✅ **Created PowerShell script** (`setup.ps1`) for easy setup
4. ✅ **Updated .env file** with proper variable names:
   - `SUPABASE_URL`
   - `SUPABASE_PUBLISHABLE_KEY` (the one the code checks — see `app/src/appstate.rs`)
   - `SUPABASE_SERVICE_ROLE_KEY` (server-side only — the app never reads it)

---

## 📝 Your .env File Variables

**Important:** the app reads env vars **at compile time** (`option_env!` in
`app/src/appstate.rs`). The two vars it actually checks are:

```bash
SUPABASE_URL=https://...                       # ✅ Your project URL (Settings → API)
SUPABASE_PUBLISHABLE_KEY=sb_pub...             # ✅ The key that makes the app "configured"
```

The others exist for other tooling, but the app **does not read** them:
`SUPABASE_ANON_KEY` (legacy name — keep in sync with the publishable key),
`SUPABASE_SERVICE_ROLE_KEY` (server-side only — never needed by the app,
don't ship it in the client), `DIRECT_CONNECTION_STRING`, `GOOGLE_CLIENT_ID`.

So the exact flow is: source `.env` (exports all names), **then rebuild**.
If the banner still shows after a plain rebuild, the values were not in the
shell environment at build time.

---

## 🚀 Step-by-Step: Run Your App

### Option A: Quick (Recommended)

Run this single command from PowerShell:

```powershell
cd C:\Users\bruno\git\das-auto\app
.\setup.ps1
```

This will:

1. Load your `.env` variables into the environment
2. Clear cargo cache
3. Build the app for web deployment
4. Show you how to launch it

### Option B: Manual Steps

If you prefer to do it manually:

```powershell
# Step 1: Navigate to app directory
cd C:\Users\bruno\git\das-auto\app

# Step 2: Load .env into environment (PowerShell)
. .\.env-loader.bat   # OR manually export each var

# Step 3: Build for web
cargo build --release --target wasm32-unknown-unknown

# Step 4: Run the app
dx serve --package das-auto --web
```

**OR simpler - if dotenv loads automatically:**

```powershell
cd C:\Users\bruno\git\das-auto\app
cargo clean
cargo build --release --target wasm32-unknown-unknown
dx serve --package das-auto --web
```

### Option C: Direct Cargo Run

Skip `dx serve` and use cargo directly:

```powershell
cd C:\Users\bruno\git\das-auto\app
cargo run --target wasm32-unknown-unknown --release
```

---

## 🎯 First Time Build Notes

### What Happens on First Build

1. `cargo clean` removes old builds (~50MB)
2. `cargo build` downloads dependencies (first time takes 5-10 mins)
3. You'll see compilation output with progress bars

**Don't worry if it seems to "hang"** - it's downloading crates from internet. Just wait.

### Expected Output

✅ Success: Compilation completes, you get your web app  
⚠️ Warnings about unused `[application]` or `[bundle]` keys - this is fine  
❌ Errors about missing env vars means your `.env` wasn't loaded properly

---

## 🔍 Troubleshooting "Supabase não configurado" Error

If you still see this error after running:

```
ERROR dx serve: cargo metadata exited with an error
```

**Possible causes:**

### 1. Build Cache Issue (Most Common)

```powershell
cd app
cargo clean
cargo build --release --target wasm32-unknown-unknown
```

### 2. .env Not Loaded

Your environment variables aren't loaded. Check this:

```powershell
# Run in PowerShell to verify env vars are set
Get-Variable -Name "SUPABASE*" | Select-Object Name,Value
```

You should see all the `SUPABASE_*` variables with their values. If they show as empty or missing, re-run the setup script.

### 3. Wrong .env File

Make sure you're using this `.env` file (not a different one):

```powershell
cd app
Test-Path ".env"     # Should return True
Get-Content ".env"   # Shows your keys
```

---

## 📱 After App Loads in Browser

Once the app is running and you see:

- ✅ "Das Auto" title
- ✅ Sign-in form (not error message)
- ✅ Email/password fields

**You're ready to test login!**

### How to Create First User Account

1. **Enter any email:** `bruno.test@example.com`
2. **Enter any password:** At least 8 characters, e.g., `test123456`
3. Click "Entrar" / Sign In
4. You'll be logged in instantly!
5. **Supabase creates your account automatically**

### To Test Existing Login

Once you've signed up once with an email/password combination, you can use those exact credentials to login anytime.

---

## 📦 Files Created/Modified Today

| File | Purpose |
| ------ | --------- |
| `app/Cargo.toml` | Added `dotenv` dependency |
| `app/build.rs` | Loads .env at compile time |
| `app/.env-loader.bat` | Batch script for Windows |
| `app/setup.ps1` | PowerShell setup guide |
| `app/.env.new` | Template with explanations |
| `app/env.txt` | Original config (read-only) |

---

## 🎓 Key Takeaways

1. **Environment variables are critical** — the app reads them at **build time** (`option_env!`), so source `.env` **before every rebuild**
2. **Your `.env` has what the code reads:**
   - `SUPABASE_URL` — project URL
   - `SUPABASE_PUBLISHABLE_KEY` — this one makes the app "configured"
3. **First build will download crates** (takes 5-10 mins on first run)
4. **No hardcoded credentials exist** - accounts are created by users
5. **Run `.\setup.ps1`** for easiest setup

---

## 🚀 Ready to Launch?

Run this command from PowerShell in the `app` directory:

```powershell
cd C:\Users\bruno\git\das-auto\app
.\setup.ps1
```

This script will build and prepare your app. Then follow its instructions to launch!

---

## 📚 Supabase Dashboard Links

- **API Keys:** <https://supabase.com/dashboard/settings/api-keys>  
- **Project Settings:** <https://supabase.com/dashboard/settings/database>  
- **Replications:** <https://supabase.com/dashboard/project/_/settings/database/replications>  

Copy keys from these pages if needed!

---

**Need help?** Check the build output for error messages or paste them here.
