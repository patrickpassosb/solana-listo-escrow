use anchor_lang::prelude::*;

#[account]
pub struct Escrow {
    pub seller: Pubkey,
    pub buyer: Pubkey,
    pub amount: u64,
    pub status: EscrowStatus,
    pub bump: u8,
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum EscrowStatus {
    Pending,
    Delivered,
    Released,
}

impl Escrow {
    pub const INIT_SPACE: usize = 32 + 32 + 8 + 1 + 1;
}
