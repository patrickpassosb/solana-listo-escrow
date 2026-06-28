# ROADMAP -- solana-listo-escrow production evolution

This prototype ships a state-machine-only escrow. The production version for Listo evolves the same program structure. Each item below is an isolated change -- not a rewrite.

## 1. Lock real SOL at initialize

**Today:** `initialize` records `amount`, transfers nothing.
**Production:** buyer (not seller) calls `initialize` and transfers `amount` lamports into the escrow PDA via a `system_program::transfer` CPI. Escrow PDA becomes the vault.
**Why:** real escrow must hold funds.

## 2. Release transfers SOL to seller

**Today:** `release` flips status to `Released`, moves no SOL.
**Production:** `release` adds a `system_program::transfer` CPI from escrow PDA to seller, then sets `Released`. Requires escrow PDA as signer (PDA seeds act as signer seeds).
**Why:** completes the "money to the right person" arc.

## 3. Timeout auto-release (solves malicious buyer)

**Today:** if buyer refuses `confirm_delivery` after receiving goods, deal is stuck forever.
**Production:** add `claim_after_timeout()` instruction. Reads `Clock` sysvar. If `status == Pending` and `now > created_at + TIMEOUT`, seller can release to themselves. Add `created_at: i64` to state. Requires shipping proof uploaded (see #4).
**Why:** the single most important missing piece. Stops buyers from holding deals hostage.

## 4. Carrier oracle for delivery proof

**Today:** buyer manually calls `confirm_delivery`.
**Production:** Loggi/Jadlog/Correios signs a delivery confirmation that is submitted on-chain (either via a carrier-authorized `confirm_delivery` variant, or via an oracle program that the escrow reads). This is core to Listo's shipping integration -- the carrier that ships the item also attests it arrived.
**Why:** removes buyer's ability to lie about delivery. Strongest trust signal for marketplace resale.

## 5. Cancel + dispute + arbitration

**Today:** no way out of `Pending` except `confirm_delivery`.
**Production:** add `cancel()` (seller-only, `Pending -> Cancelled`, refunds buyer in #1 version). Add `dispute()` (buyer-only, `Delivered -> Disputed`). Add `resolve_dispute()` (arbitrator-only, `Disputed -> Released` or `Disputed -> Refunded`). Add `arbitrator: Pubkey` to state.
**Why:** high-value items need a human escape hatch.

## 6. Multiple parallel escrows

**Today:** PDA seeds `[seller, buyer]` -- one active escrow per pair.
**Production:** seeds `[seller, buyer, escrow_id]` with `escrow_id: u64` counter on a per-seller registry account. Allows repeat customers and multi-item sales.
**Why:** production reality -- same pair transacts more than once.

## 7. Token support (not just SOL)

**Today:** `amount: u64` is just a number.
**Production:** add `token_mint: Pubkey` to state. Use SPL Token program for lock/release instead of System program. Enables USDC payments, which is what most marketplace resale wants.
**Why:** buyers don't want to pay in volatile SOL.

## Migration note

Solana programs are typically redeployed fresh for production (new program ID, new account space). Production Listo escrow will be a new program that ports the state machine and validation patterns from this prototype. The reusable assets are: the `Pending -> Delivered -> Released` state machine, the role-check patterns, the PDA derivation logic, the LiteSVM test scaffolding, and the interact script structure.
