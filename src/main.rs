use aec_core::{
    etabs::{compare_etabs, read_etabs_results},
    mcp_server::AecCoreServer,
};
use clap::{Parser, Subcommand};
use rmcp::{ServiceExt, transport::stdio};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "aec-core", version, about = "AEC automation core")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Compare a preliminary Rust base shear against ETABS base reactions.
    CompareEtabs {
        #[arg(long)]
        rust_base_shear_kn: f64,
        #[arg(long, default_value = "etabs_results.json")]
        etabs_results: PathBuf,
    },
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    match Cli::parse().command {
        Some(Commands::CompareEtabs {
            rust_base_shear_kn,
            etabs_results,
        }) => {
            let results = read_etabs_results(&etabs_results)?;
            let comparison = compare_etabs(rust_base_shear_kn, &results)?;
            println!("{}", serde_json::to_string_pretty(&comparison)?);
            Ok(())
        }
        None => {
            let running_server = AecCoreServer::new().serve(stdio()).await?;
            running_server.waiting().await?;
            Ok(())
        }
    }
}
