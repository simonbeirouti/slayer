use anchor_lang::prelude::*;

use crate::constants::*;
use crate::errors::CampaignError;
use crate::state::{Campaign, CampaignStatus, Module};

#[derive(Accounts)]
#[instruction(module_id: u8)]
pub struct AddModule<'info> {
    #[account(mut)]
    pub creator: Signer<'info>,
    
    #[account(
        mut,
        constraint = campaign.creator == creator.key() @ CampaignError::UnauthorizedCreator,
        constraint = campaign.status == CampaignStatus::Active @ CampaignError::CampaignNotActive
    )]
    pub campaign: Account<'info, Campaign>,
    
    #[account(
        init,
        payer = creator,
        space = Module::LEN,
        seeds = [b"module", campaign.key().as_ref(), module_id.to_le_bytes().as_ref()],
        bump
    )]
    pub module: Account<'info, Module>,
    
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<AddModule>,
    module_id: u8,
    ipfs_hash: String,
) -> Result<()> {
    // Validate campaign hasn't expired (allow adding modules before/during campaign)
    let current_time = Clock::get()?.unix_timestamp;
    require!(
        current_time <= ctx.accounts.campaign.end_time,
        CampaignError::CampaignExpired
    );
    
    // Validate IPFS hash
    require!(
        ipfs_hash.len() > 0 && ipfs_hash.len() <= IPFS_HASH_LENGTH,
        CampaignError::InvalidIPFSHash
    );
    
    // Validate module_id doesn't exceed total_modules
    require!(
        module_id < ctx.accounts.campaign.total_modules,
        CampaignError::InvalidModule
    );
    
    // Initialize module account
    let module = &mut ctx.accounts.module;
    module.module_id = module_id;
    module.ipfs_hash = ipfs_hash.clone();
    module.campaign = ctx.accounts.campaign.key();
    module.bump = ctx.bumps.module;
    
    // Emit event
    emit!(ModuleAdded {
        campaign: ctx.accounts.campaign.key(),
        module: ctx.accounts.module.key(),
        module_id,
        ipfs_hash,
    });
    
    Ok(())
}

#[event]
pub struct ModuleAdded {
    pub campaign: Pubkey,
    pub module: Pubkey,
    pub module_id: u8,
    pub ipfs_hash: String,
}
