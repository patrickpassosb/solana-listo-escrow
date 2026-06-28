use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Only the buyer can confirm delivery.")]
    UnauthorizedBuyer,
    #[msg("Only the seller can release the escrow.")]
    UnauthorizedSeller,
    #[msg("Escrow is not in the required status for this instruction.")]
    InvalidStatus,
}
