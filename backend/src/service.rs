use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::models::*;

/// 48 hour timelock (in seconds)
const TIMELOCK_SECONDS: i64 = 48 * 60 * 60;

/// Approval threshold (3-of-5 multisig)
const APPROVAL_THRESHOLD: usize = 3;

/// Core service that manages program upgrades
#[derive(Clone)]
pub struct ProgramUpgradeService {
    inner: Arc<Mutex<UpgradeStore>>,
}

struct UpgradeStore {
    proposals: HashMap<String, UpgradeProposal>,
    migrations: HashMap<String, MigrationStatus>,
}

impl ProgramUpgradeService {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(UpgradeStore {
                proposals: HashMap::new(),
                migrations: HashMap::new(),
            })),
        }
    }

    // --------------------------------------------------
    // PROPOSE UPGRADE
    // --------------------------------------------------
    pub fn propose_upgrade(
        &self,
        proposer: String,
        program_id: String,
        buffer_pubkey: String,
        description: String,
    ) -> UpgradeProposal {
        let mut store = self.inner.lock().unwrap();

        let proposal_id = Uuid::new_v4().to_string();
        let now = Utc::now();

        let proposal = UpgradeProposal {
            id: proposal_id.clone(),
            proposer,
            program_id,
            new_buffer: buffer_pubkey,
            description,
            proposed_at: now,
            timelock_until: None,
            approvals: HashSet::new(),
            status: UpgradeStatus::Proposed,
            executed_at: None,
        };

        store.proposals.insert(proposal_id.clone(), proposal.clone());
        proposal
    }

    // --------------------------------------------------
    // APPROVE UPGRADE
    // --------------------------------------------------
    pub fn approve_upgrade(
        &self,
        proposal_id: &str,
        approver: String,
    ) -> Result<UpgradeProposal, ServiceError> {
        let mut store = self.inner.lock().unwrap();
        let proposal = store
            .proposals
            .get_mut(proposal_id)
            .ok_or(ServiceError::ProposalNotFound)?;

        if proposal.status == UpgradeStatus::Cancelled
            || proposal.status == UpgradeStatus::Executed
        {
            return Err(ServiceError::InvalidState);
        }

        proposal.approvals.insert(approver);

        // Activate timelock once threshold met
        if proposal.approvals.len() >= APPROVAL_THRESHOLD
            && proposal.timelock_until.is_none()
        {
            proposal.status = UpgradeStatus::TimelockActive;
            proposal.timelock_until = Some(Utc::now() + Duration::seconds(TIMELOCK_SECONDS));
        }

        Ok(proposal.clone())
    }

    // --------------------------------------------------
    // EXECUTE UPGRADE
    // --------------------------------------------------
    pub fn execute_upgrade(
        &self,
        proposal_id: &str,
    ) -> Result<UpgradeProposal, ServiceError> {
        let mut store = self.inner.lock().unwrap();
        let proposal = store
            .proposals
            .get_mut(proposal_id)
            .ok_or(ServiceError::ProposalNotFound)?;

        if proposal.status != UpgradeStatus::TimelockActive {
            return Err(ServiceError::InvalidState);
        }

        let timelock_until = proposal
            .timelock_until
            .ok_or(ServiceError::TimelockNotStarted)?;

        if Utc::now() < timelock_until {
            return Err(ServiceError::TimelockActive {
                remaining_seconds: (timelock_until - Utc::now()).num_seconds(),
            });
        }

        // Simulate Solana program upgrade success
        proposal.status = UpgradeStatus::Executed;
        proposal.executed_at = Some(Utc::now());

        Ok(proposal.clone())
    }

    // --------------------------------------------------
    // CANCEL UPGRADE
    // --------------------------------------------------
    pub fn cancel_upgrade(
        &self,
        proposal_id: &str,
    ) -> Result<UpgradeProposal, ServiceError> {
        let mut store = self.inner.lock().unwrap();
        let proposal = store
            .proposals
            .get_mut(proposal_id)
            .ok_or(ServiceError::ProposalNotFound)?;

        if proposal.status == UpgradeStatus::Executed {
            return Err(ServiceError::InvalidState);
        }

        proposal.status = UpgradeStatus::Cancelled;
        Ok(proposal.clone())
    }

    // --------------------------------------------------
    // START MIGRATION
    // --------------------------------------------------
    pub fn start_migration(
        &self,
        proposal_id: &str,
        total_accounts: u64,
    ) -> Result<MigrationStatus, ServiceError> {
        let mut store = self.inner.lock().unwrap();

        let proposal = store
            .proposals
            .get(proposal_id)
            .ok_or(ServiceError::ProposalNotFound)?;

        if proposal.status != UpgradeStatus::Executed {
            return Err(ServiceError::InvalidState);
        }

        let migration = MigrationStatus {
            proposal_id: proposal_id.to_string(),
            total_accounts,
            migrated_accounts: 0,
            started_at: Utc::now(),
            completed_at: None,
        };

        store
            .migrations
            .insert(proposal_id.to_string(), migration.clone());

        Ok(migration)
    }

    // --------------------------------------------------
    // UPDATE MIGRATION PROGRESS
    // --------------------------------------------------
    pub fn update_migration_progress(
        &self,
        proposal_id: &str,
        migrated: u64,
    ) -> Result<MigrationStatus, ServiceError> {
        let mut store = self.inner.lock().unwrap();
        let migration = store
            .migrations
            .get_mut(proposal_id)
            .ok_or(ServiceError::MigrationNotFound)?;

        migration.migrated_accounts += migrated;

        if migration.migrated_accounts >= migration.total_accounts {
            migration.completed_at = Some(Utc::now());
        }

        Ok(migration.clone())
    }

    // --------------------------------------------------
    // QUERY HELPERS
    // --------------------------------------------------
    pub fn list_proposals(&self) -> Vec<UpgradeProposal> {
        let store = self.inner.lock().unwrap();
        store.proposals.values().cloned().collect()
    }

    pub fn get_proposal(
        &self,
        proposal_id: &str,
    ) -> Result<UpgradeProposal, ServiceError> {
        let store = self.inner.lock().unwrap();
        store
            .proposals
            .get(proposal_id)
            .cloned()
            .ok_or(ServiceError::ProposalNotFound)
    }

    pub fn get_migration_status(
        &self,
        proposal_id: &str,
    ) -> Result<MigrationStatus, ServiceError> {
        let store = self.inner.lock().unwrap();
        store
            .migrations
            .get(proposal_id)
            .cloned()
            .ok_or(ServiceError::MigrationNotFound)
    }
}
