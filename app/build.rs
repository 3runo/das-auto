// Build script to load .env file at compile time
//! This ensures the .env variables are available when option_env!() reads them.

use std::env;
use std::fs;

fn main() {
    // Check if .env file exists in current directory (app/)
    if let Ok(env_content) = fs::read_to_string(".env") {
        for line in env_content.lines() {
            let line = line.trim();
            // Skip comments and empty lines
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            
            // Parse KEY=value pairs
            if let Some((key, value)) = line.split_once('=') {
                let key = key.trim();
                let value = value.trim();
                
                // Strip quotes from value if present
                let value = value.trim_matches(|c| c == '"' || c == '\'');
                
                // Skip empty values or passwords marked with ***
                if value.is_empty() || value.contains("***") {
                    continue;
                }
                
                // Load into environment
                println!("cargo:rustc-env={}={}", key, value);
            }
        }
    }
}
