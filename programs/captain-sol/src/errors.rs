use anchor_lang::prelude::*;

#[error_code]
pub enum CampaignError {
    #[msg("End time must be after start time")]
    InvalidTimeRange,
    
    #[msg("Campaign is not active or has expired")]
    CampaignNotActive,
    
    #[msg("Only the campaign creator can perform this action")]
    UnauthorizedCreator,
    
    #[msg("Invalid platform wallet address provided")]
    InvalidPlatformWallet,
    
    #[msg("This module has already been completed")]
    ModuleAlreadyCompleted,
    
    #[msg("NFT limit has been reached for this campaign")]
    NFTLimitReached,
    
    #[msg("Participant has already minted an NFT for this campaign")]
    NFTAlreadyMinted,
    
    #[msg("Insufficient funds to create campaign (requires 10 SOL)")]
    InsufficientFunds,
    
    #[msg("Invalid IPFS hash format")]
    InvalidIPFSHash,
    
    #[msg("Campaign has not expired yet")]
    CampaignNotExpired,
    
    #[msg("Participant is not registered for this campaign")]
    ParticipantNotRegistered,
    
    #[msg("Module does not belong to this campaign")]
    InvalidModule,
    
    #[msg("Not all modules have been completed")]
    IncompleteModules,
    
    #[msg("Campaign has expired and is no longer accepting actions")]
    CampaignExpired,
}
