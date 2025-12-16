use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use std::sync::Arc;

use crate::models::*;
use crate::service::ProgramUpgradeService;

/// Shared application state
#[derive(Clone)]
pub struct AppState {
    pub service: Arc<ProgramUpgradeService>,
}

// --------------------------------------------------
// POST /upgrade/propose
// --------------------------------------------------
pub async fn propose_upgrade(
    State(state): State<AppState>,
    Json(req): Json<ProposeUpgradeRequest>,
) -> Result<Json<UpgradeProposal>, (StatusCode, String)> {
    let proposal = state.service.propose_upgrade(
        req.proposer,
        req.program_id,
        req.new_buffer,
        req.description,
    );

    Ok(Json(proposal))
}

// --------------------------------------------------
// POST /upgrade/:id/approve
// --------------------------------------------------
pub async fn approve_upgrade(
    State(state): State<AppState>,
    Path(proposal_id): Path<String>,
    Json(req): Json<ApproveUpgradeRequest>,
) -> Result<Json<UpgradeProposal>, (StatusCode, String)> {
    match state
        .service
        .approve_upgrade(&proposal_id, req.approver)
    {
        Ok(p) => Ok(Json(p)),
        Err(e) => Err(map_error(e)),
    }
}

// --------------------------------------------------
// POST /upgrade/:id/execute
// --------------------------------------------------
pub async fn execute_upgrade(
    State(state): State<AppState>,
    Path(proposal_id): Path<String>,
) -> Result<Json<UpgradeProposal>, (StatusCode, String)> {
    match state.service.execute_upgrade(&proposal_id) {
        Ok(p) => Ok(Json(p)),
        Err(e) => Err(map_error(e)),
    }
}

// --------------------------------------------------
// POST /upgrade/:id/cancel
// --------------------------------------------------
pub async fn cancel_upgrade(
    State(state): State<AppState>,
    Path(proposal_id): Path<String>,
) -> Result<Json<UpgradeProposal>, (StatusCode, String)> {
    match state.service.cancel_upgrade(&proposal_id) {
        Ok(p) => Ok(Json(p)),
        Err(e) => Err(map_error(e)),
    }
}

// --------------------------------------------------
// GET /upgrade/proposals
// --------------------------------------------------
pub async fn list_proposals(
    State(state): State<AppState>,
) -> Json<Vec<UpgradeProposal>> {
    let proposals = state.service.list_proposals();
    Json(proposals)
}

// --------------------------------------------------
// GET /upgrade/:id/status
// --------------------------------------------------
pub async fn get_proposal_status(
    State(state): State<AppState>,
    Path(proposal_id): Path<String>,
) -> Result<Json<UpgradeProposal>, (StatusCode, String)> {
    match state.service.get_proposal(&proposal_id) {
        Ok(p) => Ok(Json(p)),
        Err(e) => Err(map_error(e)),
    }
}

// --------------------------------------------------
// POST /migration/start
// --------------------------------------------------
pub async fn start_migration(
    State(state): State<AppState>,
    Json(req): Json<StartMigrationRequest>,
) -> Result<Json<MigrationStatus>, (StatusCode, String)> {
    match state
        .service
        .start_migration(&req.proposal_id, req.total_accounts)
    {
        Ok(m) => Ok(Json(m)),
        Err(e) => Err(map_error(e)),
    }
}

// --------------------------------------------------
// GET /migration/:id/progress
// --------------------------------------------------
pub async fn get_migration_progress(
    State(state): State<AppState>,
    Path(proposal_id): Path<String>,
) -> Result<Json<MigrationStatus>, (StatusCode, String)> {
    match state.service.get_migration_status(&proposal_id) {
        Ok(m) => Ok(Json(m)),
        Err(e) => Err(map_error(e)),
    }
}

// --------------------------------------------------
// Error Mapping Helper
// --------------------------------------------------
fn map_error(err: ServiceError) -> (StatusCode, String) {
    match err {
        ServiceError::ProposalNotFound => {
            (StatusCode::NOT_FOUND, "Proposal not found".to_string())
        }
        ServiceError::MigrationNotFound => {
            (StatusCode::NOT_FOUND, "Migration not found".to_string())
        }
        ServiceError::InvalidState => {
            (StatusCode::BAD_REQUEST, "Invalid proposal state".to_string())
        }
        ServiceError::TimelockNotStarted => {
            (StatusCode::BAD_REQUEST, "Timelock not started".to_string())
        }
        ServiceError::TimelockActive { remaining_seconds } => (
            StatusCode::FORBIDDEN,
            format!("Timelock active. {} seconds remaining", remaining_seconds),
        ),
    }
}
