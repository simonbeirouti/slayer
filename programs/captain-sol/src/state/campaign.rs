use anchor_lang::prelude::*;

#[account]
pub struct Campaign {
    /// Campaign creator's public key
    pub creator: Pubkey,
    
    /// Platform wallet that received the creation fee
    pub platform_wallet: Pubkey,
    
    /// Campaign start timestamp (Unix)
    pub start_time: i64,
    
    /// Campaign end timestamp (Unix)
    pub end_time: i64,
    
    /// Current campaign status
    pub status: CampaignStatus,
    
    /// IPFS hash for campaign metadata (stored as string)
    pub ipfs_hash: String,
    
    /// Total number of modules in this campaign
    pub total_modules: u8,
    
    /// NFT limit (0 = unlimited)
    pub nft_limit: u32,
    
    /// Number of NFTs minted so far
    pub nft_minted_count: u32,
    
    /// Bump seed for PDA derivation
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, PartialEq, Eq)]
pub enum CampaignStatus {
    Active,
    Expired,
    Closed,
}

impl Campaign {
    /// Calculate space needed for Campaign account
    /// 8 (discriminator) + 32 (creator) + 32 (platform_wallet) + 8 (start_time) + 8 (end_time)
    /// + 1 (status) + 4 + 46 (ipfs_hash string) + 1 (total_modules) + 4 (nft_limit)
    /// + 4 (nft_minted_count) + 1 (bump)
    pub const LEN: usize = 8 + 32 + 32 + 8 + 8 + 1 + 4 + 46 + 1 + 4 + 4 + 1;
    
    /// Check if campaign is currently active
    pub fn is_active(&self, current_time: i64) -> bool {
        self.status == CampaignStatus::Active
            && current_time >= self.start_time
            && current_time <= self.end_time
    }
    
    /// Check if NFT limit has been reached (0 = unlimited)
    pub fn nft_limit_reached(&self) -> bool {
        self.nft_limit > 0 && self.nft_minted_count >= self.nft_limit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_campaign_is_active() {
        let campaign = Campaign {
            creator: Pubkey::default(),
            platform_wallet: Pubkey::default(),
            start_time: 1000,
            end_time: 2000,
            status: CampaignStatus::Active,
            ipfs_hash: String::from("QmTest"),
            total_modules: 5,
            nft_limit: 100,
            nft_minted_count: 0,
            bump: 0,
        };
        
        assert!(campaign.is_active(1500));
        assert!(!campaign.is_active(500));
        assert!(!campaign.is_active(2500));
    }
    
    #[test]
    fn test_nft_limit_reached() {
        let mut campaign = Campaign {
            creator: Pubkey::default(),
            platform_wallet: Pubkey::default(),
            start_time: 1000,
            end_time: 2000,
            status: CampaignStatus::Active,
            ipfs_hash: String::from("QmTest"),
            total_modules: 5,
            nft_limit: 10,
            nft_minted_count: 10,
            bump: 0,
        };
        
        assert!(campaign.nft_limit_reached());
        
        campaign.nft_limit = 0; // Unlimited
        assert!(!campaign.nft_limit_reached());
    }
}
