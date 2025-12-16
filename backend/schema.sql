-- Upgrade proposals table
CREATE TABLE IF NOT EXISTS upgrade_proposals (
    id                  SERIAL PRIMARY KEY,
    proposal_pubkey     TEXT NOT NULL,
    proposer_pubkey     TEXT NOT NULL,
    program_pubkey      TEXT NOT NULL,
    buffer_pubkey       TEXT NOT NULL,
    description         TEXT,
    proposed_at         TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    timelock_until      TIMESTAMPTZ NOT NULL,
    approval_threshold  INTEGER NOT NULL,
    status              TEXT NOT NULL,
    executed_at         TIMESTAMPTZ
);

-- Approval history table
CREATE TABLE IF NOT EXISTS proposal_approvals (
    id              SERIAL PRIMARY KEY,
    proposal_id     INTEGER NOT NULL REFERENCES upgrade_proposals(id),
    approver_pubkey TEXT NOT NULL,
    approved_at     TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Migration jobs table
CREATE TABLE IF NOT EXISTS migrations (
    id                  SERIAL PRIMARY KEY,
    job_id              TEXT NOT NULL,
    program_pubkey      TEXT NOT NULL,
    started_at          TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    completed_at        TIMESTAMPTZ,
    total_accounts      BIGINT,
    migrated_accounts   BIGINT,
    status              TEXT NOT NULL
);

-- Rollback events
CREATE TABLE IF NOT EXISTS rollbacks (
    id              SERIAL PRIMARY KEY,
    from_program    TEXT NOT NULL,
    to_program      TEXT NOT NULL,
    triggered_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    reason          TEXT
);
