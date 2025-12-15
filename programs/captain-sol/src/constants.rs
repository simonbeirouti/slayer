use anchor_lang::prelude::*;

/// Campaign creation fee: 0.1 SOL in lamports (for testing)
pub const CAMPAIGN_FEE: u64 = 100_000_000;

/// Platform wallet that receives campaign creation fees
pub const PLATFORM_WALLET: Pubkey = pubkey!("9Hbby1f64TMhu4E9qPQwiP7gm8PLWqm72pumgo4ENpeH");
