use anchor_lang::prelude::*;

/// Campaign creation fee: 0.1 SOL in lamports (for testing)
pub const CAMPAIGN_FEE: u64 = 100_000_000;

/// Platform wallet that receives campaign creation fees
pub const PLATFORM_WALLET: Pubkey = pubkey!("2cyLu6usKxXHj8WizupsGF4Z4H5UjqYJmp5bjqLyKuxi");

/// Maximum IPFS hash length (CIDv1 base58)
pub const IPFS_HASH_LENGTH: usize = 46;
