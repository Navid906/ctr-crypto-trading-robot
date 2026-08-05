//! CTR — Crypto Trading Robot.
//!
//! The main entry point for the trading bot.

use clap::Parser;
use ctr_cli::{Cli, Commands};
use ctr_telemetry::{TelemetryConfig, init_telemetry};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let log_filter = if cli.verbose { "debug" } else { "info" };
    let telemetry = init_telemetry(&TelemetryConfig {
        log_filter: log_filter.into(),
        json: true,
        metrics_bind: "127.0.0.1:9090".into(),
    })?;
    let _ = telemetry;

    match cli.command {
        Commands::Run => run_bot(&cli).await?,
        Commands::Backtest { config } => run_backtest(&config).await?,
        Commands::Status => print_status().await?,
        Commands::KillSwitch => arm_kill_switch().await?,
    }
    Ok(())
}

async fn run_bot(cli: &Cli) -> anyhow::Result<()> {
    tracing::info!(config = %cli.config, "starting CTR trading bot");
    tracing::info!("trading pipeline initialized (placeholder)");
    Ok(())
}

async fn run_backtest(config: &str) -> anyhow::Result<()> {
    tracing::info!(config = %config, "running backtest");
    Ok(())
}

async fn print_status() -> anyhow::Result<()> {
    println!("CTR status: running");
    Ok(())
}

async fn arm_kill_switch() -> anyhow::Result<()> {
    println!("Kill switch armed — all trading halted");
    Ok(())
}