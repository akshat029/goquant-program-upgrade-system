use anchor_lang::prelude::*;

declare_id!("8NEurLEePAmBWqcTdurMGTNNZ2peZGBvfkmzAeLH6b11");

#[program]
pub mod upgrade_manager {
    use super::*;

    // --------------------------------------------------
    // 1. Propose Upgrade
    // --------------------------------------------------
    pub fn propose_upgrade(
        ctx: Context<ProposeUpgrade>,
        new_program_buffer: Pubkey,
        description: String,
    ) -> Result<()> {
        let proposal_key = ctx.accounts.proposal.key();
        let proposal = &mut ctx.accounts.proposal;
        let clock = Clock::get()?;

        proposal.id = proposal_key.to_bytes()[0] as u64;

        proposal.proposer = ctx.accounts.authority.key();
        proposal.program = ctx.accounts.program_to_upgrade.key();
        proposal.new_buffer = new_program_buffer;
        proposal.description = description;
        proposal.proposed_at = clock.unix_timestamp;

        // ❗ Timelock starts only AFTER approvals
        proposal.timelock_until = 0;

        proposal.approvals = vec![];
        proposal.approval_threshold = ctx.accounts.multisig.threshold;
        proposal.status = UpgradeStatus::Proposed;
        proposal.executed_at = None;

        emit!(UpgradeProposed {
            proposal: proposal.key(),
            proposer: proposal.proposer,
            program: proposal.program,
            new_buffer: proposal.new_buffer,
        });

        Ok(())
    }

    // --------------------------------------------------
    // 2. Approve Upgrade
    // --------------------------------------------------
    pub fn approve_upgrade(ctx: Context<ApproveUpgrade>) -> Result<()> {
        let proposal = &mut ctx.accounts.proposal;
        let multisig = &ctx.accounts.multisig;
        let signer = ctx.accounts.authority.key();

        require!(
            multisig.members.contains(&signer),
            UpgradeError::NotMultisigMember
        );

        require!(
            proposal.status == UpgradeStatus::Proposed
                || proposal.status == UpgradeStatus::TimelockActive,
            UpgradeError::InvalidStatus
        );

        // Prevent double approval
        if !proposal.approvals.contains(&signer) {
            proposal.approvals.push(signer);
        }

        // Activate timelock once threshold met
        if (proposal.approvals.len() as u8) >= proposal.approval_threshold
            && proposal.status == UpgradeStatus::Proposed
        {
            let clock = Clock::get()?;
            proposal.status = UpgradeStatus::TimelockActive;
            proposal.timelock_until =
                clock.unix_timestamp + ctx.accounts.program_state.timelock_duration;
        }

        emit!(UpgradeApproved {
            proposal: proposal.key(),
            approver: signer,
            approvals: proposal.approvals.len() as u8,
        });

        Ok(())
    }

    // --------------------------------------------------
    // 3. Execute Upgrade
    // --------------------------------------------------
    pub fn execute_upgrade(ctx: Context<ExecuteUpgrade>) -> Result<()> {
        let proposal = &mut ctx.accounts.proposal;
        let program_state = &mut ctx.accounts.program_state;
        let clock = Clock::get()?;

        require!(
            proposal.status == UpgradeStatus::TimelockActive,
            UpgradeError::InvalidStatus
        );

        require!(
            clock.unix_timestamp >= proposal.timelock_until,
            UpgradeError::TimelockActive
        );

        require!(
            (proposal.approvals.len() as u8) >= proposal.approval_threshold,
            UpgradeError::InsufficientApprovals
        );

        // Track staged upgrade buffer
        program_state.upgrade_buffer = proposal.new_buffer;

        // Record executed upgrade metadata
        program_state.pending_upgrade = Some(PendingUpgrade {
            new_program_hash: [0u8; 32], // placeholder hash
            scheduled_time: clock.unix_timestamp,
            proposal_time: proposal.proposed_at,
            approved_by: proposal.approvals.clone(),
        });

        proposal.status = UpgradeStatus::Executed;
        proposal.executed_at = Some(clock.unix_timestamp);

        emit!(UpgradeExecuted {
            proposal: proposal.key(),
            program: proposal.program,
            new_buffer: proposal.new_buffer,
        });

        Ok(())
    }

    // --------------------------------------------------
    // 4. Cancel Upgrade
    // --------------------------------------------------
    pub fn cancel_upgrade(ctx: Context<CancelUpgrade>) -> Result<()> {
        let proposal = &mut ctx.accounts.proposal;
        let multisig = &ctx.accounts.multisig;
        let signer = ctx.accounts.authority.key();

        require!(
            multisig.members.contains(&signer),
            UpgradeError::NotMultisigMember
        );

        require!(
            proposal.status != UpgradeStatus::Executed,
            UpgradeError::AlreadyExecuted
        );

        proposal.status = UpgradeStatus::Cancelled;

        emit!(UpgradeCancelled {
            proposal: proposal.key(),
            cancelled_by: signer,
        });

        Ok(())
    }

    // --------------------------------------------------
    // 5. Migrate Account State
    // --------------------------------------------------
    pub fn migrate_account(ctx: Context<MigrateAccount>) -> Result<()> {
        let version = &mut ctx.accounts.version;

        if !version.migrated {
            let clock = Clock::get()?;
            version.migrated = true;
            version.migrated_at = Some(clock.unix_timestamp);
        }

        // Real migration logic intentionally omitted
        Ok(())
    }
}

/////////////////////////////////////////////////
// Accounts
/////////////////////////////////////////////////

#[account]
pub struct UpgradeProposal {
    pub id: u64,
    pub proposer: Pubkey,
    pub program: Pubkey,
    pub new_buffer: Pubkey,
    pub description: String,
    pub proposed_at: i64,
    pub timelock_until: i64,
    pub approvals: Vec<Pubkey>,
    pub approval_threshold: u8,
    pub status: UpgradeStatus,
    pub executed_at: Option<i64>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum UpgradeStatus {
    Proposed,
    TimelockActive,
    Executed,
    Cancelled,
}

#[account]
pub struct MultisigConfig {
    pub members: Vec<Pubkey>,
    pub threshold: u8,
    pub upgrade_authority: Pubkey,
}

#[account]
pub struct ProgramUpgradeState {
    pub authority: Pubkey,
    pub upgrade_buffer: Pubkey,
    pub timelock_duration: i64,
    pub pending_upgrade: Option<PendingUpgrade>,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone)]
pub struct PendingUpgrade {
    pub new_program_hash: [u8; 32],
    pub scheduled_time: i64,
    pub proposal_time: i64,
    pub approved_by: Vec<Pubkey>,
}

#[account]
pub struct AccountVersion {
    pub version: u32,
    pub migrated: bool,
    pub migrated_at: Option<i64>,
}

/////////////////////////////////////////////////
// Contexts
/////////////////////////////////////////////////

#[derive(Accounts)]
pub struct ProposeUpgrade<'info> {
    #[account(init, payer = authority, space = 8 + 512)]
    pub proposal: Account<'info, UpgradeProposal>,

    /// CHECK: Program being upgraded
    pub program_to_upgrade: UncheckedAccount<'info>,

    pub multisig: Account<'info, MultisigConfig>,

    #[account(mut, has_one = authority)]
    pub program_state: Account<'info, ProgramUpgradeState>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct ApproveUpgrade<'info> {
    #[account(mut)]
    pub proposal: Account<'info, UpgradeProposal>,

    pub multisig: Account<'info, MultisigConfig>,

    #[account(has_one = authority)]
    pub program_state: Account<'info, ProgramUpgradeState>,

    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct ExecuteUpgrade<'info> {
    #[account(mut)]
    pub proposal: Account<'info, UpgradeProposal>,

    #[account(mut, has_one = authority)]
    pub program_state: Account<'info, ProgramUpgradeState>,

    pub authority: Signer<'info>,

    /// CHECK: governed program
    pub program_to_upgrade: UncheckedAccount<'info>,

    /// CHECK: buffer containing new program
    pub new_program_buffer: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct CancelUpgrade<'info> {
    #[account(mut)]
    pub proposal: Account<'info, UpgradeProposal>,
    pub multisig: Account<'info, MultisigConfig>,
    pub authority: Signer<'info>,
}

#[derive(Accounts)]
pub struct MigrateAccount<'info> {
    #[account(mut)]
    pub version: Account<'info, AccountVersion>,

    /// CHECK: legacy account
    pub old_account: UncheckedAccount<'info>,

    pub authority: Signer<'info>,
}

/////////////////////////////////////////////////
// Events
/////////////////////////////////////////////////

#[event]
pub struct UpgradeProposed {
    pub proposal: Pubkey,
    pub proposer: Pubkey,
    pub program: Pubkey,
    pub new_buffer: Pubkey,
}

#[event]
pub struct UpgradeApproved {
    pub proposal: Pubkey,
    pub approver: Pubkey,
    pub approvals: u8,
}

#[event]
pub struct UpgradeExecuted {
    pub proposal: Pubkey,
    pub program: Pubkey,
    pub new_buffer: Pubkey,
}

#[event]
pub struct UpgradeCancelled {
    pub proposal: Pubkey,
    pub cancelled_by: Pubkey,
}

/////////////////////////////////////////////////
// Errors
/////////////////////////////////////////////////

#[error_code]
pub enum UpgradeError {
    #[msg("Caller is not a multisig member")]
    NotMultisigMember,
    #[msg("Upgrade already executed")]
    AlreadyExecuted,
    #[msg("Timelock still active")]
    TimelockActive,
    #[msg("Insufficient approvals")]
    InsufficientApprovals,
    #[msg("Invalid proposal status")]
    InvalidStatus,
}
    