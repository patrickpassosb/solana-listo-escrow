use crate::error::ErrorCode;
use crate::state::{Escrow, EscrowStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Release<'info> {
    #[account(
        mut,
        seeds = [b"escrow", seller.key().as_ref(), buyer.key().as_ref()],
        bump = escrow.bump,
    )]
    pub escrow: Account<'info, Escrow>,
    pub seller: Signer<'info>,
    /// CHECK: buyer is referenced for PDA derivation; validated by PDA derivation
    pub buyer: UncheckedAccount<'info>,
}

pub fn handle_release(ctx: Context<Release>) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;
    require_keys_eq!(
        escrow.seller,
        ctx.accounts.seller.key(),
        ErrorCode::UnauthorizedSeller
    );
    require!(
        escrow.status == EscrowStatus::Delivered,
        ErrorCode::InvalidStatus
    );
    escrow.status = EscrowStatus::Released;
    Ok(())
}
