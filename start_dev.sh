#!/bin/bash

# Load Supabase variables from app/.env
# We use grep to find the line, cut to get the value, and xargs to trim whitespace
export SUPABASE_URL=$(grep "^SUPABASE_URL=" app/.env | cut -d'=' -f2 | tr -d '\r' | xargs)
export SUPABASE_PUBLISHABLE_KEY=$(grep "^SUPABASE_PUBLISHABLE_KEY=" app/.env | cut -d'=' -f2 | tr -d '\r' | xargs)

# Verify they were loaded
if [ -z "$SUPABASE_URL" ]; then
    echo "Error: Failed to load SUPABASE_URL from app/.env"
    exit 1
fi

echo "Environment variables loaded. Navigating to app directory..."
cd app

echo "Starting dev server (iOS)..."
dx serve --ios
