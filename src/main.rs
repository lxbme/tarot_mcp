mod service;
mod tarot;

use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService,
    session::local::LocalSessionManager,
};
use rmcp::{ServiceExt, transport::io::stdio};
use service::TarotService;
use tokio_util::sync::CancellationToken;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if std::env::args().skip(1).any(|a| a == "--stdio") {
        eprintln!("Tarot MCP server running in stdio mode");
        let service = TarotService.serve(stdio()).await?;
        service.waiting().await?;
        return Ok(());
    }

    let addr = "0.0.0.0:3000";
    println!("Tarot MCP server listening on http://{addr}/mcp");

    let ct = CancellationToken::new();

    let config = StreamableHttpServerConfig::default()
        .with_cancellation_token(ct.child_token())
        .disable_allowed_hosts();

    let service: StreamableHttpService<TarotService, LocalSessionManager> =
        StreamableHttpService::new(
            || Ok(TarotService),
            Default::default(),
            config,
        );

    let router = axum::Router::new().nest_service("/mcp", service);
    let tcp_listener = tokio::net::TcpListener::bind(addr).await?;

    tokio::spawn({
        let ct = ct.clone();
        async move {
            let _ = axum::serve(tcp_listener, router)
                .with_graceful_shutdown(async move { ct.cancelled_owned().await })
                .await;
        }
    });

    tokio::signal::ctrl_c().await?;
    ct.cancel();

    Ok(())
}
