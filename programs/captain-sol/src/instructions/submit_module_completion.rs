use anchor_lang::prelude::*;

use crate::errors::CampaignError;
use crate::state::{Campaign, Module, ParticipantProgress};

#[derive(Accounts)]
pub struct SubmitModuleCompletion<'info> {
    #[account(mut)]
    pub participant: Signer<'info>,
    
    #[account(
        mut,
        constraint = campaign.is_active(Clock::get()?.unix_timestamp) @ CampaignError::CampaignNotActive
    )]
    pub campaign: Account<'info, Campaign>,
    
    #[account(
        constraint = module.campaign == campaign.key() @ CampaignError::InvalidModule
    )]
    pub module: Account<'info, Module>,
    
    #[account(
        mut,
        seeds = [b"participant", campaign.key().as_ref(), participant.key().as_ref()],
        bump = participant_progress.bump,
        constraint = participant_progress.participant == participant.key() @ CampaignError::ParticipantNotRegistered
    )]
    pub participant_progress: Account<'info, ParticipantProgress>,
    
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<SubmitModuleCompletion>) -> Result<()> {
    let progress = &mut ctx.accounts.participant_progress;
    let module_id = ctx.accounts.module.module_id;
    
    // Check if module already completed
    require!(
        !progress.is_module_completed(module_id),
        CampaignError::ModuleAlreadyCompleted
    );
    
    // Mark module as completed
    progress.mark_module_completed(module_id);
    
    msg!("Module {} completed. Progress: {}/{}", 
        module_id, 
        progress.count_completed_modules(ctx.accounts.campaign.total_modules),
        ctx.accounts.campaign.total_modules
    );
    
    // Emit module completion event
    emit!(ModuleCompleted {
        campaign: ctx.accounts.campaign.key(),
        participant: ctx.accounts.participant.key(),
        module: ctx.accounts.module.key(),
        module_id,
        completed_count: progress.count_completed_modules(ctx.accounts.campaign.total_modules),
    });
    
    // Check if all modules are completed
    if progress.all_modules_completed(ctx.accounts.campaign.total_modules) {
        msg!("All modules completed! Participant can now mint NFT.");
        
        // Emit campaign completion event
        emit!(CampaignCompleted {
            campaign: ctx.accounts.campaign.key(),
            participant: ctx.accounts.participant.key(),
            ipfs_hash: ctx.accounts.campaign.ipfs_hash.clone(),
        });
    }
    
    Ok(())
}

#[event]
pub struct ModuleCompleted {
    pub campaign: Pubkey,
    pub participant: Pubkey,
    pub module: Pubkey,
    pub module_id: u8,
    pub completed_count: u8,
}

#[event]
pub struct CampaignCompleted {
    pub campaign: Pubkey,
    pub participant: Pubkey,
    pub ipfs_hash: String,
}
