use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing_subscriber;

mod api;
mod service;
mod models;
mod solana_client;

use api::*;
use service::ProgramUpgradeService;

#[tokio::main]
async fn main() {
    // Logging
    tracing_subscriber::fmt()
        .with_target(false)
        .compact()
        .init();

    // Core service
    let service = Arc::new(ProgramUpgradeService::new());
    let state = AppState { service };

    // Router
    let app = Router::new()
        .route("/upgrade/propose", post(propose_upgrade))
        .route("/upgrade/:id/approve", post(approve_upgrade))
        .route("/upgrade/:id/execute", post(execute_upgrade))
        .route("/upgrade/:id/cancel", post(cancel_upgrade))
        .route("/upgrade/proposals", get(list_proposals))
        .route("/upgrade/:id/status", get(get_proposal_status))
        .route("/migration/start", post(start_migration))
        .route("/migration/:id/progress", get(get_migration_progress))
        .with_state(state);

    // Bind listener
    let listener = TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to bind port 3000");

    println!("🚀 Backend listening on http://0.0.0.0:3000");

    // Start server (Axum 0.6)
    axum::serve(listener, app)
        .await
        .expect("Server failed");
}
