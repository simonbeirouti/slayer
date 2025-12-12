use anchor_lang::prelude::*;

#[account]
pub struct Module {
    /// Module ID (0-indexed)
    pub module_id: u8,
    
    /// IPFS hash reference for module metadata
    pub ipfs_hash: String,
    
    /// Campaign this module belongs to
    pub campaign: Pubkey,
    
    /// Bump seed for PDA derivation
    pub bump: u8,
}

impl Module {
    /// Calculate space needed for Module account
    /// 8 (discriminator) + 1 (module_id) + 4 + 46 (ipfs_hash string)
    /// + 32 (campaign) + 1 (bump)
    pub const LEN: usize = 8 + 1 + 4 + 46 + 32 + 1;
}
