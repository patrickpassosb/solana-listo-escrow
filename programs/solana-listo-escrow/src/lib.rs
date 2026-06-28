pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use instructions::*;
pub use state::*;

declare_id!("4fDJEKebxR87iBWnFsQD4KT6fNNbqyUsZKB4bqR8hT3q");

#[program]
pub mod solana_listo_escrow {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, amount: u64) -> Result<()> {
        initialize::handle_initialize(ctx, amount)
    }

    pub fn confirm_delivery(ctx: Context<ConfirmDelivery>) -> Result<()> {
        confirm_delivery::handle_confirm_delivery(ctx)
    }

    pub fn release(ctx: Context<Release>) -> Result<()> {
        release::handle_release(ctx)
    }
}
