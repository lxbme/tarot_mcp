mod service;
mod tarot;

use rmcp::{ServiceExt, transport::sse_server::SseServer, transport::stdio};
use service::TarotService;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if std::env::args().skip(1).any(|a| a == "--stdio") {
        eprintln!("Tarot MCP server running in stdio mode");
        let service = TarotService.serve(stdio()).await?;
        service.waiting().await?;
        return Ok(());
    }

    let addr = "0.0.0.0:3000";
    println!("Tarot MCP server listening on http://{addr}/sse");

    let ct = SseServer::serve(addr.parse()?)
        .await?
        .with_service(|| TarotService);

    tokio::signal::ctrl_c().await?;
    ct.cancel();
    Ok(())
}
