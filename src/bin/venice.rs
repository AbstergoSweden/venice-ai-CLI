use anyhow::Result;
use clap::Parser;
use venice_ai_cli::cli;

#[tokio::main]
async fn main() -> Result<()> {
    let args = cli::Args::parse();
    cli::run(args).await
}
