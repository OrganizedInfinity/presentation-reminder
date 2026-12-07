use std::path::PathBuf;

use anyhow::{Context, Result};

#[derive(Debug, Clone)]
pub struct Config {
    pub token: String,
    pub database_path: PathBuf,
    pub guild_id: Option<u64>,
    pub admin_role_id: Option<u64>,
    pub default_log_channel_id: Option<u64>,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let token = std::env::var("DISCORD_TOKEN")
            .context("DISCORD_TOKEN is required (see .env.example)")?;
        let database_path = std::env::var("DATABASE_PATH")
            .unwrap_or_else(|_| "./data/presentations.db".to_string())
            .into();
        let guild_id = parse_optional_u64("GUILD_ID")?;
        let admin_role_id = parse_optional_u64("ADMIN_ROLE_ID")?;
        let default_log_channel_id = parse_optional_u64("DEFAULT_LOG_CHANNEL_ID")?;

        Ok(Self {
            token,
            database_path,
            guild_id,
            admin_role_id,
            default_log_channel_id,
        })
    }
}

fn parse_optional_u64(name: &str) -> Result<Option<u64>> {
    match std::env::var(name) {
        Ok(value) if !value.trim().is_empty() => value
            .trim()
            .parse::<u64>()
            .with_context(|| format!("{name} must be a Discord snowflake"))
            .map(Some),
        _ => Ok(None),
    }
}
