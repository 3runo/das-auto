#!/usr/bin/env bash
# das-auto-supabase-setup.sh
# Quick setup script for Supabase integration

set -e

echo "🚗 Das Auto - Supabase Setup"
echo "============================="

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# Check if .env exists
if [ -f "app/.env" ]; then
    echo -e "${GREEN}✅ .env file found${NC}"
    # Hide sensitive values in output
    echo "   SUPABASE_URL: ${SUPABASE_URL:0:10}..."
else
    echo -e "${YELLOW}⚠️  .env file not found. Copy from example first:${NC}"
    cp app/.env.example app/.env
    echo "   Edit app/.env with your Supabase credentials:"
    echo "     SUPABASE_URL=..."
    echo "     SUPABASE_ANON_KEY=..."
    echo "     SUPABASE_SERVICE_ROLE_KEY=..."
    echo "     SUPABASE_PUBLISHABLE_KEY=..."
fi

# Check if migrations folder exists
if [ -d "app/migrations" ]; then
    echo -e "${GREEN}✅ Migration files found${NC}"
    MIGRATION_COUNT=$(ls app/migrations/*.sql | wc -l)
    echo "   ${MIGRATION_COUNT} migration(s) ready to deploy"
else
    echo -e "${YELLOW}⚠️  No migration files in app/migrations/${NC}"
fi

echo ""
echo "📋 Next steps:"
echo "1. Fill in your Supabase credentials in app/.env"
echo "2. Deploy migrations to Supabase SQL Editor or use supabase db push"
echo "3. Run: cargo build && npm run build (for web)"
echo ""

# Offer to deploy migrations if supabase CLI is installed
if command -v supabase &> /dev/null; then
    echo -e "${YELLOW}supabase CLI found. Want to deploy migrations?${NC}"
    read -p "Press Enter to continue or Ctrl+C to skip..."
    if [ $? -eq 0 ]; then
        supabase link --project-ref $(cat app/.env 2>/dev/null | grep "^SUPABASE_URL=" | cut -d'=' -f2 | sed 's|https://||')
        supabase migration up --from-file=app/migrations/
    fi
else
    echo -e "${YELLOW}supabase CLI not found. Deploy migrations manually via Supabase Dashboard.${NC}"
fi

echo ""
echo -e "${GREEN}Setup complete!${NC}"
echo "Read: app/SUPABASE_SETUP.md for detailed instructions"
