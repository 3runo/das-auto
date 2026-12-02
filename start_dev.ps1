# Load Supabase variables from app/.env
$env:SUPABASE_URL = (Get-Content app/.env | Select-String "^SUPABASE_URL=" | ForEach-Object { $_.ToString().Split('=')[1].Trim() })
$env:SUPABASE_PUBLISHABLE_KEY = (Get-Content app/.env | Select-String "^SUPABASE_PUBLISHABLE_KEY=" | ForEach-Object { $_.ToString().Split('=')[1].Trim() })

# Verify they were loaded
if ([string]::IsNullOrEmpty($env:SUPABASE_URL)) {
    Write-Error "Failed to load SUPABASE_URL from app/.env"
    pause
    exit
}

Write-Host "Environment variables loaded. Navigating to app directory..." -ForegroundColor Green
cd app

Write-Host "Starting dev server..." -ForegroundColor Green
dx serve --web
