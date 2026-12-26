//! `sk-cli`: administration tasks run from a terminal.
//!
//! ```text
//! sk-cli migrate                                    # apply pending database migrations
//! sk-cli seed --config sk-config.yaml               # register the users listed in a file
//! sk-cli import-quotes --file content/quotes.yaml   # import quotes and the home journey
//! sk-cli import-portfolio --folder content/portfolio # import case studies and technologies
//! sk-cli import-articles --folder content/articles   # import articles and their topics
//! sk-cli import-resume --file content/resume.yaml   # import the profile and the career catalogue
//! sk-cli import-reading --file content/reading.yaml # replace the reading notebook (after the quotes)
//! sk-cli import-posts --file content/posts.yaml     # replace the posts put forward on the home page
//!                                                   # (these four leave what the workshop edited, unless --replace-edited)
//! sk-cli import-cities --cities cities5000.txt --regions admin1CodesASCII.txt
//!                                                   # import GeoNames' cities
//! sk-cli passkey-link                               # print a link to register the owner's passkey
//! sk-cli reindex                                    # rebuild what the search index suggests
//! ```

mod article_files;
mod edited;
mod import_articles;
mod import_cities;
mod import_portfolio;
mod import_quotes;
mod import_resume;
mod import_site;
mod passkey_link;
mod portfolio_files;
mod quotes_file;
mod reindex;
mod resume_file;
mod seed;
mod seed_file;
mod site_files;

use std::path::PathBuf;

use anyhow::Context;
use clap::{Parser, Subcommand};
use sk_kernel::{CONTENT_CHANNEL, ContentTopic};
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
    /// Import quotes, and the steps of the home page they illustrate, from a
    /// YAML file. Quotes with the same slug are replaced.
    ImportQuotes {
        /// Path to the YAML file (see `content-example/quotes.yaml`).
        #[arg(long)]
        file: PathBuf,
        /// Replace what was edited in the workshop too.
        #[arg(long)]
        replace_edited: bool,
    },
    /// Import technologies and case studies from a content folder. Those
    /// with the same slug are replaced, so importing again updates them; a
    /// text rewritten in the workshop is kept unless `--replace-rewritten`.
    ImportPortfolio {
        /// The folder (see `content-example/portfolio/`).
        #[arg(long)]
        folder: PathBuf,
        /// Replace the texts rewritten in the workshop too.
        #[arg(long)]
        replace_rewritten: bool,
    },
    /// Import topics and articles from a content folder. An article already
    /// at one of its addresses is replaced, so importing again updates it.
    ImportArticles {
        /// The folder (see `content-example/articles/`).
        #[arg(long)]
        folder: PathBuf,
    },
    /// Import the owner's profile and career catalogue (experiences,
    /// education, skills, certifications) from a YAML file. Items with the
    /// same slug are replaced.
    ImportResume {
        /// Path to the YAML file (see `content-example/resume.yaml`).
        #[arg(long)]
        file: PathBuf,
        /// Replace what was edited in the workshop too.
        #[arg(long)]
        replace_edited: bool,
    },
    /// Replace the reading notebook with a YAML file: each book and the
    /// quote kept from it, which must already be imported.
    ImportReading {
        /// Path to the YAML file (see `content-example/reading.yaml`).
        #[arg(long)]
        file: PathBuf,
        /// Replace what was edited in the workshop too.
        #[arg(long)]
        replace_edited: bool,
    },
    /// Replace the publications put forward on the home page with a YAML
    /// file: links out to the owner's social networks.
    ImportPosts {
        /// Path to the YAML file (see `content-example/posts.yaml`).
        #[arg(long)]
        file: PathBuf,
        /// Replace what was edited in the workshop too.
        #[arg(long)]
        replace_edited: bool,
    },
    /// Replace the cities offered by the city field with GeoNames' dumps
    /// (fetched by `apps/cli/geonames/fetch.sh`).
    ImportCities {
        /// `cities5000.txt`, or another `cities*.txt` dump.
        #[arg(long)]
        cities: PathBuf,
        /// `admin1CodesASCII.txt`: the names of the first-level divisions.
        #[arg(long)]
        regions: PathBuf,
    },
    /// Print a link, valid once for 15 minutes, that registers a passkey on
    /// the owner's account: the first one, or one replacing lost devices.
    PasskeyLink {
        /// The site's public address.
        #[arg(long, env = "SITE_URL", default_value = "http://localhost:3100")]
        site_url: String,
    },
    /// Rebuild what the search index suggests (the recruiters invited and
    /// their companies) from the database: after a restore, or once the
    /// index missed an invitation.
    Reindex,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // A missing `.env` file is fine: variables may come from the environment.
    dotenvy::dotenv().ok();
    // Logs go to standard error: the standard output carries what a command
    // prints, such as the passkey link, alone.
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();
    let database_url = cli
        .database_url
        .context("DATABASE_URL must be set, in the environment or with --database-url")?;
    let pool = PgPool::connect(&database_url)
        .await
        .context("cannot connect to the database")?;

    let notifier = pool.clone();

    let changed = match cli.command {
        Command::Migrate => migrate(&pool).await.map(|()| None),
        Command::Seed { config } => seed::run(pool, &config)
            .await
            .map(|()| Some(ContentTopic::Identity)),
        Command::ImportQuotes {
            file,
            replace_edited,
        } => import_quotes::run(pool, &file, replace_edited)
            .await
            .map(|()| Some(ContentTopic::Site)),
        Command::ImportPortfolio {
            folder,
            replace_rewritten,
        } => import_portfolio::run(pool, &folder, replace_rewritten)
            .await
            .map(|()| Some(ContentTopic::Portfolio)),
        Command::ImportArticles { folder } => import_articles::run(pool, &folder)
            .await
            .map(|()| Some(ContentTopic::Blog)),
        Command::ImportResume {
            file,
            replace_edited,
        } => import_resume::run(pool, &file, replace_edited)
            .await
            .map(|()| Some(ContentTopic::Resume)),
        Command::ImportReading {
            file,
            replace_edited,
        } => import_site::reading(pool, &file, replace_edited)
            .await
            .map(|()| Some(ContentTopic::Site)),
        Command::ImportPosts {
            file,
            replace_edited,
        } => import_site::posts(pool, &file, replace_edited)
            .await
            .map(|()| Some(ContentTopic::Site)),
        Command::ImportCities { cities, regions } => import_cities::run(pool, &cities, &regions)
            .await
            .map(|()| None),
        Command::Reindex => reindex::run(pool).await.map(|()| None),
        Command::PasskeyLink { site_url } => {
            passkey_link::run(pool, &site_url).await.map(|()| None)
        }
    }?;

    if let Some(topic) = changed {
        announce(&notifier, topic).await;
    }

    Ok(())
}

/// Tells the running web server what changed, so its cache forgets it. A
/// server that does not hear it forgets anyway within minutes.
async fn announce(pool: &PgPool, topic: ContentTopic) {
    let notice = sqlx::query("SELECT pg_notify($1, $2)")
        .bind(CONTENT_CHANNEL)
        .bind(topic.code())
        .execute(pool)
        .await;

    if let Err(error) = notice {
        tracing::warn!(%error, %topic, "cannot announce the change: the site will see it within minutes");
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
