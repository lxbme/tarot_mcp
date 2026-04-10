mod service;
mod tarot;

use rmcp::transport::sse_server::SseServer;
use service::TarotService;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let addr = "0.0.0.0:3000";
    println!("Tarot MCP server listening on http://{addr}/sse");

    let ct = SseServer::serve(addr.parse()?)
        .await?
        .with_service(|| TarotService);

    tokio::signal::ctrl_c().await?;
    ct.cancel();
    Ok(())
}
