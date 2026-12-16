use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

declare_id!("VietEscrow111111111111111111111111111111111");

/// VietEscrow: Low-Fee Cross-Border Freelance Milestone USDC Escrow on Solana
/// Built for Superteam Vietnam — "Bring Your Web2 Ideas Onchain" (1,000+ USDC Bounty)
#[program]
pub mod viet_escrow {
    use super::*;

    pub fn create_milestone_escrow(
        ctx: Context<CreateMilestoneEscrow>,
        escrow_id: u64,
        amount_usdc: u64,
        deadline_ts: i64,
        spec_sha256: [u8; 32],
    ) -> Result<()> {
        require!(amount_usdc > 0, EscrowError::InvalidAmount);
        let clock = Clock::get()?;
        require!(deadline_ts > clock.unix_timestamp, EscrowError::InvalidDeadline);

        let escrow = &mut ctx.accounts.escrow_state;
        escrow.escrow_id = escrow_id;
        escrow.client = ctx.accounts.client.key();
        escrow.freelancer = ctx.accounts.freelancer.key();
        escrow.arbiter = ctx.accounts.arbiter.key();
        escrow.amount_usdc = amount_usdc;
        escrow.deadline_ts = deadline_ts;
        escrow.spec_sha256 = spec_sha256;
        escrow.deliverable_sha256 = [0u8; 32];
        escrow.status = EscrowStatus::Funded;
        escrow.bump = ctx.bumps.escrow_state;

        let cpi_accounts = Transfer {
            from: ctx.accounts.client_usdc.to_account_info(),
            to: ctx.accounts.vault_usdc.to_account_info(),
            authority: ctx.accounts.client.to_account_info(),
        };
        token::transfer(
            CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts),
            amount_usdc,
        )?;

        Ok(())
    }

    pub fn submit_deliverable(
        ctx: Context<SubmitDeliverable>,
        deliverable_sha256: [u8; 32],
    ) -> Result<()> {
        let escrow = &mut ctx.accounts.escrow_state;
        require!(escrow.status == EscrowStatus::Funded, EscrowError::InvalidState);
        require_keys_eq!(ctx.accounts.freelancer.key(), escrow.freelancer, EscrowError::Unauthorized);
        require!(deliverable_sha256 != [0u8; 32], EscrowError::EmptyDeliverableHash);

        escrow.deliverable_sha256 = deliverable_sha256;
        escrow.status = EscrowStatus::Submitted;
        Ok(())
    }

    pub fn approve_and_release(ctx: Context<ReleaseEscrow>) -> Result<()> {
        let escrow = &mut ctx.accounts.escrow_state;
        require!(
            escrow.status == EscrowStatus::Submitted || escrow.status == EscrowStatus::Funded,
            EscrowError::InvalidState
        );
        require_keys_eq!(ctx.accounts.client.key(), escrow.client, EscrowError::Unauthorized);

        // 0.5% protocol fee (50 bps) vs Upwork's 10%-15% + FX spread
        let fee = escrow.amount_usdc / 200;
        let payout = escrow.amount_usdc.checked_sub(fee).unwrap();

        let id_bytes = escrow.escrow_id.to_le_bytes();
        let seeds = &[
            b"escrow",
            escrow.client.as_ref(),
            id_bytes.as_ref(),
            &[escrow.bump],
        ];
        let signer = &[&seeds[..]];

        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.to_account_info(),
                Transfer {
                    from: ctx.accounts.vault_usdc.to_account_info(),
                    to: ctx.accounts.freelancer_usdc.to_account_info(),
                    authority: escrow.to_account_info(),
                },
                signer,
            ),
            payout,
        )?;

        if fee > 0 {
            token::transfer(
                CpiContext::new_with_signer(
                    ctx.accounts.token_program.to_account_info(),
                    Transfer {
                        from: ctx.accounts.vault_usdc.to_account_info(),
                        to: ctx.accounts.treasury_usdc.to_account_info(),
                        authority: escrow.to_account_info(),
                    },
                    signer,
                ),
                fee,
            )?;
        }

        escrow.status = EscrowStatus::Released;
        Ok(())
    }

    pub fn open_dispute(ctx: Context<OpenDispute>) -> Result<()> {
        let escrow = &mut ctx.accounts.escrow_state;
        require!(
            escrow.status == EscrowStatus::Funded || escrow.status == EscrowStatus::Submitted,
            EscrowError::InvalidState
        );
        let caller = ctx.accounts.caller.key();
        require!(
            caller == escrow.client || caller == escrow.freelancer,
            EscrowError::Unauthorized
        );
        escrow.status = EscrowStatus::Disputed;
        Ok(())
    }
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum EscrowStatus {
    Funded,
    Submitted,
    Released,
    Disputed,
    Refunded,
}

#[account]
pub struct EscrowState {
    pub escrow_id: u64,
    pub client: Pubkey,
    pub freelancer: Pubkey,
    pub arbiter: Pubkey,
    pub amount_usdc: u64,
    pub deadline_ts: i64,
    pub spec_sha256: [u8; 32],
    pub deliverable_sha256: [u8; 32],
    pub status: EscrowStatus,
    pub bump: u8,
}

#[derive(Accounts)]
#[instruction(escrow_id: u64)]
pub struct CreateMilestoneEscrow<'info> {
    #[account(mut)]
    pub client: Signer<'info>,
    /// CHECK: Freelancer wallet receiving payout
    pub freelancer: UncheckedAccount<'info>,
    /// CHECK: Mutually agreed arbiter PDA / multisig
    pub arbiter: UncheckedAccount<'info>,
    #[account(
        init,
        payer = client,
        space = 8 + 8 + 32 + 32 + 32 + 8 + 8 + 32 + 32 + 1 + 1,
        seeds = [b"escrow", client.key().as_ref(), &escrow_id.to_le_bytes()],
        bump
    )]
    pub escrow_state: Account<'info, EscrowState>,
    #[account(mut)]
    pub client_usdc: Account<'info, TokenAccount>,
    #[account(mut)]
    pub vault_usdc: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct SubmitDeliverable<'info> {
    pub freelancer: Signer<'info>,
    #[account(mut)]
    pub escrow_state: Account<'info, EscrowState>,
}

#[derive(Accounts)]
pub struct ReleaseEscrow<'info> {
    pub client: Signer<'info>,
    #[account(mut)]
    pub escrow_state: Account<'info, EscrowState>,
    #[account(mut)]
    pub vault_usdc: Account<'info, TokenAccount>,
    #[account(mut)]
    pub freelancer_usdc: Account<'info, TokenAccount>,
    #[account(mut)]
    pub treasury_usdc: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

#[derive(Accounts)]
pub struct OpenDispute<'info> {
    pub caller: Signer<'info>,
    #[account(mut)]
    pub escrow_state: Account<'info, EscrowState>,
}

#[error_code]
pub enum EscrowError {
    #[msg("Escrow amount must be greater than zero")]
    InvalidAmount,
    #[msg("Deadline must be in the future")]
    InvalidDeadline,
    #[msg("Invalid escrow state transition")]
    InvalidState,
    #[msg("Caller is not authorized for this escrow action")]
    Unauthorized,
    #[msg("Deliverable SHA-256 hash cannot be all zeros")]
    EmptyDeliverableHash,
}
