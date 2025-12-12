use anchor_lang::prelude::*;

use crate::errors::CampaignError;
use crate::state::{Campaign, ParticipantProgress};

#[derive(Accounts)]
pub struct RegisterParticipant<'info> {
    #[account(mut)]
    pub participant: Signer<'info>,
    
    #[account(
        constraint = campaign.is_active(Clock::get()?.unix_timestamp) @ CampaignError::CampaignNotActive
    )]
    pub campaign: Account<'info, Campaign>,
    
    #[account(
        init,
        payer = participant,
        space = ParticipantProgress::LEN,
        seeds = [b"participant", campaign.key().as_ref(), participant.key().as_ref()],
        bump
    )]
    pub participant_progress: Account<'info, ParticipantProgress>,
    
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<RegisterParticipant>) -> Result<()> {
    let current_time = Clock::get()?.unix_timestamp;
    
    // Initialize participant progress
    let progress = &mut ctx.accounts.participant_progress;
    progress.participant = ctx.accounts.participant.key();
    progress.campaign = ctx.accounts.campaign.key();
    progress.completed_modules = ParticipantProgress::init_completed_modules(
        ctx.accounts.campaign.total_modules
    );
    progress.nft_minted = false;
    progress.registered_at = current_time;
    progress.bump = ctx.bumps.participant_progress;
    
    // Emit event
    emit!(ParticipantRegistered {
        campaign: ctx.accounts.campaign.key(),
        participant: ctx.accounts.participant.key(),
        registered_at: current_time,
    });
    
    Ok(())
}

#[event]
pub struct ParticipantRegistered {
    pub campaign: Pubkey,
    pub participant: Pubkey,
    pub registered_at: i64,
}
