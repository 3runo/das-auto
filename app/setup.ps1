# Das Auto - Supabase Setup Script (PowerShell)
# ============================================================

Write-Host "🚗 Das Auto - Supabase Configuration"
Write-Host "======================================"
Write-Host ""

$envFile = Join-Path $PSScriptRoot ".env"

# Function to load env file into PowerShell
function LoadEnv {
    param([string]$filePath)
    
    if (-not (Test-Path $filePath)) {
        Write-Host "❌ Error: .env file not found at $filePath" -ForegroundColor Red
        return
    }
    
    Write-Host "📄 Loading environment variables from $filePath..."
    Get-Content $filePath | ForEach-Object {
        $_ | Select-String -Pattern '^\s*([A-Za-z_][A-Za-z0-9_]*)=(.*)$' | ForEach-Object {
            $line = $_.Matches.Groups[1].Value.Trim()
            $value = $_.Matches.Groups[2].Value.Trim()
            
            # Skip comments and empty lines
            if ($line.StartsWith('#') -or [string]::IsNullOrWhiteSpace($value)) {
                return
            }
            
            # Remove quotes from value
            $value = $value -replace '^["|\'](.*)["|\']$', '$1'
            
            # Skip if value looks like a password placeholder
            if ($value -eq "***" -or [string]::IsNullOrWhiteSpace($value)) {
                Write-Host "⏭️  Skipping: $line" -ForegroundColor Yellow
                return
            }
            
            # Set environment variable (remove existing one first)
            Remove-Item "env:$line" -ErrorAction SilentlyContinue
            Set-Variable -Name $line -Value $value -Scope Process
        }
    }
    
    Write-Host "✅ Environment variables loaded!" -ForegroundColor Green
}

# Load .env file
LoadEnv $envFile

Write-Host ""
Write-Host "📋 Variables you need to provide in .env:"
Write-Host "   1. SUPABASE_ANON_KEY (from Settings → API)"
Write-Host "   2. SUPABASE_SERVICE_ROLE_KEY (from Settings → API)"  
Write-Host "   3. PostgreSQL password in DIRECT_CONNECTION_STRING"
Write-Host ""

# Check if keys are loaded
$hasAnonKey = $env:SUPABASE_ANON_KEY -and ($env:SUPABASE_ANON_KEY -ne 'sb_publishable_9xn89qsJILae5WtKx7-dKQ_4hV_9bY6')
$hasSecretKey = $env:SECRET_KEY -and ($env:SECRET_KEY -ne '')

if (-not $hasAnonKey) {
    Write-Host "⚠️  Warning: SUPABASE_ANON_KEY not found. Using PUBLISHABLE_KEY instead." -ForegroundColor Yellow
}

Write-Host ""
Write-Host "🔨 Building app..."
Write-Host ""

# Clear cache and build
cargo clean > $null 2>&1
if ($LASTEXITCODE -ne 0) {
    Write-Host "⚠️  cargo clean may take a moment for first run" -ForegroundColor Yellow
}

cargo build --release --target wasm32-unknown-unknown
$exitCode = $LASTEXITCODE

if ($exitCode -eq 0) {
    Write-Host ""
    Write-Host "✅ Build successful!" -ForegroundColor Green
    Write-Host ""
    Write-Host "🚀 Launch the app with:" -ForegroundColor Cyan
    Write-Host "   dx serve --package das-auto --web" -ForegroundColor White
    Write-Host ""
    Write-Host "Or simply run:" -ForegroundColor Cyan  
    Write-Host "   cargo run --target wasm32-unknown-unknown --release" -ForegroundColor White
} else {
    Write-Host ""
    Write-Host "❌ Build failed. Please check the error messages above." -ForegroundColor Red
    Write-Host ""
    Write-Host "Common issues:" -ForegroundColor Yellow
    Write-Host "   1. Missing SUPABASE_ANON_KEY in .env"
    Write-Host "   2. cargo dependency errors"
    Write-Host "   3. .env file has syntax errors"
}

Write-Host ""
Write-Host "=============================================================" -ForegroundColor Cyan
