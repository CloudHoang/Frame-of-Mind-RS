use std::net::SocketAddr;
use std::sync::Arc;

use anyhow::Result;
use tracing_subscriber::EnvFilter;
use frame_of_mind_rs::config::DataPaths;
use frame_of_mind_rs::manager::AppManager;
use frame_of_mind_rs::tv::samsung_frame::SamsungFrameDriver;
use frame_of_mind_rs::web::build_router;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("frame_of_mind_rs=info,tower_http=warn")),
        )
        .init();

    let data_dir = std::env::var("DATA_DIR").unwrap_or_else(|_| "/data".to_string());
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8080);

    let paths = DataPaths::new(&data_dir);
    let driver = Arc::new(SamsungFrameDriver);
    let mgr = AppManager::new(paths, driver).await?;
    mgr.start_background_tasks();

    let app = build_router(mgr);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!(%addr, data_dir = %data_dir, "Frame of Mind RS listening");

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
