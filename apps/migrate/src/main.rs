use std::process::ExitCode;

use tokio_postgres::NoTls;
use tracing_subscriber::EnvFilter;

mod embedded {
    use refinery::embed_migrations;
    embed_migrations!("../../db/refinery");
}

const DATABASE_URL_KEY: &str = "DATABASE_URL";
const DATABASE_URL_EXAMPLE: &str =
    "postgres://postgres:postgres@localhost:5433/ahlan_commerce";

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

fn require_database_url() -> Result<String, String> {
    match std::env::var(DATABASE_URL_KEY) {
        Ok(url) if !url.trim().is_empty() => Ok(url),
        Ok(_) | Err(_) => Err(format!(
            "{DATABASE_URL_KEY} must be set, for example {DATABASE_URL_EXAMPLE}"
        )),
    }
}

async fn run() -> Result<(), String> {
    let database_url = require_database_url()?;

    let (mut client, connection) = tokio_postgres::connect(&database_url, NoTls)
        .await
        .map_err(|err| format!("failed to connect to PostgreSQL: {err}"))?;
    tokio::spawn(async move {
        if let Err(err) = connection.await {
            tracing::error!(error = %err, "PostgreSQL connection closed");
        }
    });

    let runner = embedded::migrations::runner();
    let pending: Vec<_> = runner.get_migrations().iter().map(|m| m.name()).collect();
    tracing::info!(count = pending.len(), "embedded Refinery migrations");
    for name in &pending {
        tracing::info!(migration = %name, "migration available");
    }

    let report = runner
        .run_async(&mut client)
        .await
        .map_err(|err| format!("Refinery migration failed: {err}"))?;

    let applied = report.applied_migrations();
    if applied.is_empty() {
        tracing::info!("no new migrations applied (already up to date)");
    } else {
        for migration in applied {
            tracing::info!(
                version = migration.version(),
                name = %migration.name(),
                "migration applied"
            );
        }
    }

    let history = runner
        .get_applied_migrations_async(&mut client)
        .await
        .map_err(|err| format!("failed to read Refinery history: {err}"))?;
    tracing::info!(count = history.len(), "Refinery schema history");
    for migration in history {
        tracing::info!(
            version = migration.version(),
            name = %migration.name(),
            "history entry"
        );
    }

    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    init_tracing();
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("migrate: {err}");
            ExitCode::FAILURE
        }
    }
}
