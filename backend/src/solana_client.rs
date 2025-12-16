use solana_client::rpc_client::RpcClient;
use solana_sdk::{
    commitment_config::CommitmentConfig,
    pubkey::Pubkey,
};
use anyhow::Result;
use std::sync::Arc;

#[derive(Clone)]
pub struct SolanaClient {
    pub rpc_url: String,
    rpc: Arc<RpcClient>,
}

impl SolanaClient {
    /// Create Solana client from environment
    pub fn new_from_env() -> Result<Self> {
        let rpc_url = std::env::var("RPC_URL")
            .unwrap_or_else(|_| "http://localhost:8899".to_string());

        let rpc = RpcClient::new_with_commitment(
            rpc_url.clone(),
            CommitmentConfig::confirmed(),
        );

        Ok(Self {
            rpc_url,
            rpc: Arc::new(rpc),
        })
    }

    /// Fetch current cluster timestamp (for timelock validation)
    pub fn get_current_timestamp(&self) -> Result<i64> {
        let slot = self.rpc.get_slot()?;
        let block_time = self.rpc.get_block_time(slot)?;
        Ok(block_time)
    }

    /// Check whether a program account exists
    pub fn program_exists(&self, program_id: &Pubkey) -> Result<bool> {
        Ok(self.rpc.get_account(program_id).is_ok())
    }

    /// Verify program buffer exists (mock verification)
    pub fn verify_program_buffer(&self, buffer: &Pubkey) -> Result<()> {
        self.rpc
            .get_account(buffer)
            .map(|_| ())
            .map_err(|e| anyhow::anyhow!("Invalid program buffer: {}", e))
    }

    /// Simulate program upgrade execution
    ///
    /// Real BPF upgrade CPI intentionally omitted
    pub fn simulate_program_upgrade(
        &self,
        program_id: &Pubkey,
        new_buffer: &Pubkey,
    ) -> Result<()> {
        self.verify_program_buffer(new_buffer)?;
        self.program_exists(program_id)?;

        Ok(())
    }
}
