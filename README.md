Upgrade Manager Backend — REST API + Solana Governance Skeleton

This backend is part of a larger assignment to design a secure upgrade & governance system for Solana programs.
It exposes a clean REST API that simulates how upgrade proposals would be created, approved, executed, and cancelled in a decentralized environment.

This project includes:

A Rust + Axum backend server

A PostgreSQL-ready SQLx database layer (optional)

A Solana client abstraction for future on-chain integration

A full Anchor on-chain program skeleton (in separate folder)

Support for proposals, approvals, execution, cancellation, and migration jobs

🚀 Features
Backend API

✔ Create an upgrade proposal
✔ Approve a proposal
✔ Execute a proposal (simulated)
✔ Cancel a proposal
✔ Trigger account migration
✔ Query migration progress
✔ DB support (optional)
✔ Solana RPC abstraction (no RPC calls in skeleton)

🧩 Project Structure
.
├── backend/
│   ├── src/
│   │   ├── api.rs           → REST API endpoints
│   │   ├── service.rs       → Upgrade, multisig, timelock & migration logic
│   │   ├── models.rs        → Request / response & state models
│   │   ├── solana_client.rs → Solana RPC abstraction (stubbed)
│   │   ├── db.rs            → Optional database integration
│   │   └── main.rs          → Axum server bootstrap
│   │
│   ├── Cargo.toml
│   ├── Cargo.lock
│   └── schema.sql
│
├── upgrade-manager/
│   ├── programs/
│   │   └── upgrade-manager/
│   │       ├── src/
│   │       │   ├── lib.rs        → Anchor program entrypoint
│   │       │   ├── instructions/→ Upgrade & migration instructions
│   │       │   ├── state.rs      → On-chain accounts
│   │       │   ├── error.rs      → Program errors
│   │       │   └── constants.rs  → Program constants
│   │       │
│   │       └── Cargo.toml
│   │
│   ├── Anchor.toml
│   ├── Cargo.toml
│   ├── Cargo.lock
│   └── rust-toolchain.toml
│
├── README.md
└── Architecture.pdf



⚙️ Technologies

Component	                                                Tech Used
Web Framework                                            	Axum 0.7
Runtime	                                                    Tokio
DB Layer	                                                SQLx (Postgres optional)
Serialization	                                            Serde
Logging	                                                    tracing + env-filter
Solana	                                                    solana-sdk + anchor-client
On-chain	                                                Anchor (separate /upgrade-manager)

🚦 Running the Backend
1️⃣ Install Rust

https://rustup.rs

2️⃣ Run the server
cargo run


This starts the server on:

http://127.0.0.1:8080

🧪 API Endpoints

Health Check
GET /health


Response:

ok

Create Upgrade Proposal
POST /upgrade/propose


Body  ----->

{
  "program_pubkey": "dummy-program",
  "buffer_pubkey": "dummy-buffer",
  "description": "Test proposal"
}


Response  ------>

{
  "proposal_id": "generated-uuid"
}

Approve Proposal
POST /upgrade/{id}/approve


Response:

{
  "status": "approved",
  "proposal_id": "{id}"
}

Execute Proposal
POST /upgrade/{id}/execute


Response:

{
  "status": "executed",
  "proposal_id": "{id}"
}

Cancel Proposal
POST /upgrade/{id}/cancel

Start Migration Job
POST /migration/start


Response:

{
  "job_id": "uuid"
}

Check Migration Job Progress
GET /migration/progress/{job_id}

📘 Notes

The backend simulates logic only — no real Solana RPC calls or DB writes.

The structure mirrors a real production upgrade flow but keeps complexity minimal.

It is ready to be extended into a full governance backend.

📦 Deployment

Set environment variables:

RPC_URL=https://api.mainnet-beta.solana.com
DATABASE_URL=postgres://user:pass@localhost/db
RUST_LOG=info


Run:

cargo run --release

🛠 Future Improvements

Real Solana program upgrade via BPF loader CPI

Store proposal states in Postgres

Multisig approval enforcement

Additional governance features

Frontend dashboard in React or Next.js