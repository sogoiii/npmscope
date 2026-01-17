use clap::Parser;
use npm_stats::cli::{execute, Cli};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    // Initialize tracing
    let env_filter = if cli.verbose {
        "npm_stats=debug,info"
    } else {
        "npm_stats=warn"
    };

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| env_filter.into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Execute command
    if let Err(e) = execute(cli.command, cli.format, cli.chart, cli.no_color, cli.no_progress, cli.pretty).await {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }

    Ok(())
}
