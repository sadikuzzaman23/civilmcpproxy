use aec_core::mcp_server::AecCoreServer;
use rmcp::{ServiceExt, transport::stdio};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let running_server = AecCoreServer::new().serve(stdio()).await?;
    running_server.waiting().await?;
    Ok(())
}
