mod api;
mod cache;
mod cli;
mod config;
mod history;
mod repl;
mod repl_helper;
mod settings;
mod slash;
mod stats;
mod tools;

use anyhow::Result;
use clap::Parser;

#[tokio::main]
async fn main() -> Result<()> {
    let args = cli::Args::parse();
    cli::run(args).await
}
