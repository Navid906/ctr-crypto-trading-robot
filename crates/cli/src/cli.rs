//! CLI argument parsing.

use clap::{Parser, Subcommand};

/// CTR — Crypto Trading Robot.
#[derive(Debug, Parser)]
#[command(name = "ctr", version, about = "CTR — Crypto Trading Robot")]
pub struct Cli {
    /// Path to the configuration file.
    #[arg(short, long, default_value = "ctr.toml")]
    pub config: String,

    /// Enable verbose logging.
    #[arg(short, long)]
    pub verbose: bool,

    /// The subcommand to run.
    #[command(subcommand)]
    pub command: Commands,
}

/// Available subcommands.
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// Run the trading bot.
    Run,
    /// Run a backtest.
    Backtest {
        /// Path to the backtest config.
        #[arg(short, long)]
        config: String,
    },
    /// Show the current status.
    Status,
    /// Arm the kill switch.
    KillSwitch,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn parses_run_command() {
        let cli = Cli::parse_from(["ctr", "run"]);
        assert!(matches!(cli.command, Commands::Run));
    }

    #[test]
    fn parses_backtest_command() {
        let cli = Cli::parse_from(["ctr", "backtest", "--config", "bt.toml"]);
        match cli.command {
            Commands::Backtest { config } => assert_eq!(config, "bt.toml"),
            _ => panic!("expected backtest"),
        }
    }
}