use anchor_lang::prelude::*;

declare_id!("13cJ7sYnRSfvynNpYhJhPgSpfeTC7FH4WbF3Mrnt3x3b");

mod constants;
mod errors;
mod state;
mod instructions;

use instructions::*;

#[program]
pub mod captain_sol {
    use super::*;

    pub fn initialize_campaign(
        ctx: Context<InitializeCampaign>,
        campaign_id: u64,
        ipfs_hash: String,
        start_time: i64,
        end_time: i64,
        total_modules: u8,
        nft_limit: u32,
    ) -> Result<()> {
        instructions::initialize_campaign::handler(
            ctx,
            campaign_id,
            ipfs_hash,
            start_time,
            end_time,
            total_modules,
            nft_limit,
        )
    }

    pub fn add_module(
        ctx: Context<AddModule>,
        module_id: u8,
        ipfs_hash: String,
    ) -> Result<()> {
        instructions::add_module::handler(ctx, module_id, ipfs_hash)
    }

    pub fn register_participant(ctx: Context<RegisterParticipant>) -> Result<()> {
        instructions::register_participant::handler(ctx)
    }

    pub fn submit_module_completion(ctx: Context<SubmitModuleCompletion>) -> Result<()> {
        instructions::submit_module_completion::handler(ctx)
    }

    pub fn close_campaign(ctx: Context<CloseCampaign>) -> Result<()> {
        instructions::close_campaign::handler(ctx)
    }

    pub fn mint_completion_nft(ctx: Context<MintCompletionNft>) -> Result<()> {
        instructions::mint_completion_nft::handler(ctx)
    }
}
