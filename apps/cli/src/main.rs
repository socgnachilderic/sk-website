//! `sk-cli`: administration tasks run from a terminal.
//!
//! ```text
//! sk-cli migrate                       # apply pending database migrations
//! sk-cli seed --config sk-config.yaml  # register the users listed in a file
//! ```

mod seed;
mod seed_file;

use std::path::PathBuf;

use anyhow::Context;
use clap::{Parser, Subcommand};
use sqlx::PgPool;
use tracing_subscriber::EnvFilter;

#[derive(Debug, Parser)]
#[command(version, about)]
struct Cli {
    /// PostgreSQL connection string.
    #[arg(long, env = "DATABASE_URL", hide_env_values = true, global = true)]
    database_url: Option<String>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Apply the pending database migrations.
    Migrate,
    /// Register the users described in a YAML file. Existing users are skipped.
    Seed {
        /// Path to the YAML file (see `sk-config-example.yaml`).
        #[arg(long, env = "WEBSITE_CONFIG_PATH")]
        config: PathBuf,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // A missing `.env` file is fine: variables may come from the environment.
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let cli = Cli::parse();
    let database_url = cli
        .database_url
        .context("DATABASE_URL must be set, in the environment or with --database-url")?;
    let pool = PgPool::connect(&database_url)
        .await
        .context("cannot connect to the database")?;

    match cli.command {
        Command::Migrate => migrate(&pool).await,
        Command::Seed { config } => seed::run(pool, &config).await,
    }
}

async fn migrate(pool: &PgPool) -> anyhow::Result<()> {
    sqlx::migrate!("../../migrations")
        .run(pool)
        .await
        .context("cannot apply the migrations")?;
    tracing::info!("database is up to date");
    Ok(())
}
