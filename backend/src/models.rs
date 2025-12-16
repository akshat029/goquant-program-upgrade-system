use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use std::collections::HashSet;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq)]
pub enum UpgradeStatus {
    Proposed,
    TimelockActive,
    Executed,
    Cancelled,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct UpgradeProposal {
    pub id: String,
    pub proposer: String,
    pub program_id: String,
    pub new_buffer: String,
    pub description: String,
    pub proposed_at: DateTime<Utc>,
    pub timelock_until: Option<DateTime<Utc>>,
    pub approvals: HashSet<String>,
    pub status: UpgradeStatus,
    pub executed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProposeUpgradeRequest {
    pub proposer: String,
    pub program_id: String,
    pub new_buffer: String,
    pub description: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApproveUpgradeRequest {
    pub approver: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct MigrationStatus {
    pub proposal_id: String,
    pub total_accounts: u64,
    pub migrated_accounts: u64,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct StartMigrationRequest {
    pub proposal_id: String,
    pub total_accounts: u64,
}

#[derive(Debug)]
pub enum ServiceError {
    ProposalNotFound,
    MigrationNotFound,
    InvalidState,
    TimelockNotStarted,
    TimelockActive { remaining_seconds: i64 },
}
