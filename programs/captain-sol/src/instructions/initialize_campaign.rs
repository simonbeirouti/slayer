use anchor_lang::prelude::*;
use anchor_lang::system_program::{transfer, Transfer};

use crate::constants::*;
use crate::errors::CampaignError;
use crate::state::{Campaign, CampaignStatus};

#[derive(Accounts)]
#[instruction(campaign_id: u64)]
pub struct InitializeCampaign<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    
    #[account(
        init,
        payer = creator,
        space = Campaign::LEN,
        seeds = [b"campaign", creator.key().as_ref(), campaign_id.to_le_bytes().as_ref()],
        bump
    )]
    pub campaign: Account<'info, Campaign>,
    
    /// CHECK: Platform wallet address validated against constant
    #[account(
        mut,
    )]
    pub platform_wallet: AccountInfo<'info>,
    
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<InitializeCampaign>,
    campaign_id: u64,
    ipfs_hash: String,
    start_time: i64,
    end_time: i64,
    total_modules: u8,
    nft_limit: u32,
) -> Result<()> {
    // Log platform wallet addresses for debugging
    msg!("Expecting Platform Wallet: {}", PLATFORM_WALLET);
    msg!("Received Platform Wallet: {}", ctx.accounts.platform_wallet.key());

    // Validate platform wallet
    require!(
        ctx.accounts.platform_wallet.key() == PLATFORM_WALLET,
        CampaignError::InvalidPlatformWallet
    );

    // Validate time range
    require!(end_time > start_time, CampaignError::InvalidTimeRange);
    
    // Validate IPFS hash length (basic validation)
    require!(
        ipfs_hash.len() > 0,
        CampaignError::InvalidIPFSHash
    );
    
    // Validate total modules
    require!(total_modules > 0, CampaignError::InvalidIPFSHash);
    
    // Transfer 10 SOL from creator to platform wallet
    let transfer_accounts = Transfer {
        from: ctx.accounts.creator.to_account_info(),
        to: ctx.accounts.platform_wallet.to_account_info(),
    };
    
    let transfer_ctx = CpiContext::new(
        ctx.accounts.system_program.to_account_info(),
        transfer_accounts,
    );
    
    transfer(transfer_ctx, CAMPAIGN_FEE)?;
    
    // Initialize campaign account
    let campaign = &mut ctx.accounts.campaign;
    campaign.creator = ctx.accounts.creator.key();

    campaign.start_time = start_time;
    campaign.end_time = end_time;
    campaign.status = CampaignStatus::Active;
    campaign.ipfs_hash = ipfs_hash.clone();
    campaign.total_modules = total_modules;
    campaign.nft_limit = nft_limit;
    campaign.nft_minted_count = 0;
    campaign.bump = ctx.bumps.campaign;
    
    // Emit event
    emit!(CampaignCreated {
        campaign: ctx.accounts.campaign.key(),
        creator: ctx.accounts.creator.key(),
        ipfs_hash,
        start_time,
        end_time,
        total_modules,
        nft_limit,
    });
    
    Ok(())
}

#[event]
pub struct CampaignCreated {
    pub campaign: Pubkey,
    pub creator: Pubkey,
    pub ipfs_hash: String,
    pub start_time: i64,
    pub end_time: i64,
    pub total_modules: u8,
    pub nft_limit: u32,
}
