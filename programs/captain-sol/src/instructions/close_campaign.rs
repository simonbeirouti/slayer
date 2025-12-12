use anchor_lang::prelude::*;

use crate::errors::CampaignError;
use crate::state::{Campaign, CampaignStatus};

#[derive(Accounts)]
pub struct CloseCampaign<'info> {
    pub creator: Signer<'info>,
    
    #[account(
        mut,
        constraint = campaign.creator == creator.key() @ CampaignError::UnauthorizedCreator,
        constraint = Clock::get()?.unix_timestamp > campaign.end_time @ CampaignError::CampaignNotExpired
    )]
    pub campaign: Account<'info, Campaign>,
}

pub fn handler(ctx: Context<CloseCampaign>) -> Result<()> {
    let campaign = &mut ctx.accounts.campaign;
    let campaign_key = campaign.key();
    let nft_count = campaign.nft_minted_count;
    
    campaign.status = CampaignStatus::Closed;
    
    // Emit event
    emit!(CampaignClosed {
        campaign: campaign_key,
        nft_minted_count: nft_count,
    });
    
    Ok(())
}

#[event]
pub struct CampaignClosed {
    pub campaign: Pubkey,
    pub nft_minted_count: u32,
}
