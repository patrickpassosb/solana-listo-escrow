use crate::error::ErrorCode;
use crate::state::{Escrow, EscrowStatus};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct ConfirmDelivery<'info> {
    #[account(
        mut,
        seeds = [b"escrow", seller.key().as_ref(), buyer.key().as_ref()],
        bump = escrow.bump,
    )]
    pub escrow: Account<'info, Escrow>,
    pub buyer: Signer<'info>,
    /// CHECK: seller is referenced for PDA derivation; validated by PDA derivation
    pub seller: UncheckedAccount<'info>,
}

pub fn handle_confirm_delivery(ctx: Context<ConfirmDelivery>) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;
    require_keys_eq!(
        escrow.buyer,
        ctx.accounts.buyer.key(),
        ErrorCode::UnauthorizedBuyer
    );
    require!(
        escrow.status == EscrowStatus::Pending,
        ErrorCode::InvalidStatus
    );
    escrow.status = EscrowStatus::Delivered;
    Ok(())
}
