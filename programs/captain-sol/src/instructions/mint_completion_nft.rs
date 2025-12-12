use anchor_lang::prelude::*;
use anchor_spl::token_2022::Token2022;

use crate::errors::CampaignError;
use crate::state::{Campaign, ParticipantProgress};

#[derive(Accounts)]
pub struct MintCompletionNft<'info> {
    #[account(mut)]
    pub participant: Signer<'info>,
    
    #[account(mut)]
    pub campaign: Account<'info, Campaign>,
    
    #[account(
        mut,
        seeds = [b"participant", campaign.key().as_ref(), participant.key().as_ref()],
        bump = participant_progress.bump,
        constraint = participant_progress.participant == participant.key() @ CampaignError::ParticipantNotRegistered
    )]
    pub participant_progress: Account<'info, ParticipantProgress>,
    
    /// NFT mint PDA - unique per participant per campaign
    /// CHECK: This account is initialized as a Token2022 mint
    #[account(
        mut,
        seeds = [b"nft", campaign.key().as_ref(), participant.key().as_ref()],
        bump,
    )]
    pub nft_mint: UncheckedAccount<'info>,
    
    
    /// Participant's token account for the NFT (PDA-based for program control)
    /// CHECK: This PDA is created and initialized by the program with proper ownership to token_program
    #[account(
        init,
        payer = participant,
        space = 165, // Token2022 account size
        seeds = [b"nft_token", campaign.key().as_ref(), participant.key().as_ref()],
        bump,
        owner = token_program.key(),
    )]
    pub nft_token_account: AccountInfo<'info>,
    
    pub token_program: Program<'info, Token2022>,
    pub system_program: Program<'info, System>,
}


pub fn handler(ctx: Context<MintCompletionNft>) -> Result<()> {
    // Get keys before mutable borrows
    let campaign_key = ctx.accounts.campaign.key();
    let participant_key = ctx.accounts.participant.key();
    
    let progress = &mut ctx.accounts.participant_progress;
    let campaign = &mut ctx.accounts.campaign;
    
    // Validate campaign is still active (not expired)
    let current_time = Clock::get()?.unix_timestamp;
    require!(
        campaign.is_active(current_time),
        CampaignError::CampaignNotActive
    );
    
    // Verify all modules completed
    require!(
        progress.all_modules_completed(campaign.total_modules),
        CampaignError::IncompleteModules
    );
    
    // Verify NFT not already minted
    require!(!progress.nft_minted, CampaignError::NFTAlreadyMinted);
    
    // Check NFT limit
    require!(!campaign.nft_limit_reached(), CampaignError::NFTLimitReached);
    
    let campaign_key = campaign.key();
    let participant_key = ctx.accounts.participant.key();
    let bump = ctx.bumps.nft_mint;
    
    let seeds = &[
        b"nft",
        campaign_key.as_ref(),
        participant_key.as_ref(),
        &[bump],
    ];
    let signer_seeds = &[&seeds[..]];
    
    // Calculate rent for mint account (82 bytes for basic mint)
    let mint_size = 82;
    let rent = Rent::get()?;
    let mint_rent = rent.minimum_balance(mint_size);
    
    anchor_lang::solana_program::program::invoke_signed(
        &anchor_lang::solana_program::system_instruction::create_account(
            ctx.accounts.participant.key,
            ctx.accounts.nft_mint.key,
            mint_rent,
            mint_size as u64,
            &ctx.accounts.token_program.key(),
        ),
        &[
            ctx.accounts.participant.to_account_info(),
            ctx.accounts.nft_mint.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
        signer_seeds,
    )?;
    
    // Initialize the mint
    anchor_lang::solana_program::program::invoke_signed(
        &spl_token_2022::instruction::initialize_mint2(
            &ctx.accounts.token_program.key(),
            ctx.accounts.nft_mint.key,
            ctx.accounts.nft_mint.key, // mint authority
            Some(ctx.accounts.nft_mint.key), // freeze authority
            0, // decimals
        )?,
        &[
            ctx.accounts.nft_mint.to_account_info(),
        ],
        signer_seeds,
    )?;
    
    // Initialize the PDA token account
    let token_account_seeds = &[
        b"nft_token",
        campaign_key.as_ref(),
        participant_key.as_ref(),
        &[ctx.bumps.nft_token_account],
    ];
    
    anchor_lang::solana_program::program::invoke_signed(
        &spl_token_2022::instruction::initialize_account3(
            &ctx.accounts.token_program.key(),
            ctx.accounts.nft_token_account.key,
            ctx.accounts.nft_mint.key,
            ctx.accounts.participant.key,
        )?,
        &[
            ctx.accounts.nft_token_account.to_account_info(),
            ctx.accounts.nft_mint.to_account_info(),
        ],
        &[token_account_seeds],
    )?;
    
    // Mint 1 NFT to participant
    anchor_lang::solana_program::program::invoke_signed(
        &spl_token_2022::instruction::mint_to(
            &ctx.accounts.token_program.key(),
            ctx.accounts.nft_mint.key,
            ctx.accounts.nft_token_account.to_account_info().key,
            ctx.accounts.nft_mint.key, // mint authority
            &[],
            1,
        )?,
        &[
            ctx.accounts.nft_mint.to_account_info(),
            ctx.accounts.nft_token_account.to_account_info(),
            ctx.accounts.nft_mint.to_account_info(),
        ],
        signer_seeds,
    )?;
    
    // Freeze the token account to make it soulbound (non-transferable)
    anchor_lang::solana_program::program::invoke_signed(
        &spl_token_2022::instruction::freeze_account(
            &ctx.accounts.token_program.key(),
            ctx.accounts.nft_token_account.to_account_info().key,
            ctx.accounts.nft_mint.key,
            ctx.accounts.nft_mint.key, // freeze authority
            &[],
        )?,
        &[
            ctx.accounts.nft_token_account.to_account_info(),
            ctx.accounts.nft_mint.to_account_info(),
            ctx.accounts.nft_mint.to_account_info(),
        ],
        signer_seeds,
    )?;
    
    // Update state
    campaign.nft_minted_count += 1;
    progress.nft_minted = true;
    
    // Emit event
    emit!(NFTMinted {
        campaign: campaign.key(),
        participant: ctx.accounts.participant.key(),
        nft_mint: ctx.accounts.nft_mint.key(),
        timestamp: Clock::get()?.unix_timestamp,
    });
    
    msg!("NFT minted and frozen. Mint: {}", ctx.accounts.nft_mint.key());
    
    Ok(())
}

#[event]
pub struct NFTMinted {
    pub campaign: Pubkey,
    pub participant: Pubkey,
    pub nft_mint: Pubkey,
    pub timestamp: i64,
}
