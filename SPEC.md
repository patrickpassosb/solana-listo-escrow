# SPEC.md — solana-listo-escrow

> **For the executing agent:** This document is the complete source of truth. A reference scaffold already exists in this directory (`Anchor.toml`, `Cargo.toml`, `programs/`, `scripts/interact.js`, `tests/`, etc.). You may use it as-is, fix it, or rewrite it — as long as the final program matches this spec and the submission checklist at the bottom is satisfied. Do not ask the user clarifying questions unless this spec is genuinely ambiguous; everything you need is here.

---

## 1. Mission context

**User:** Patrick Passos (@patrickpassosb), 20yo Brazilian builder, founder of **Listo** (agent-friendly P2P resale marketplace solving unreliable OLX/Facebook Marketplace shipping).

**Bounty:** Superteam Brasil / Web3Experts "Solana Speedrun: do zero ao deploy em 1 hora".
- Prize: $1,500 split equally among all valid submissions.
- Eligibility: in-person Workshop 3 participants.
- Deadline: deliver today (workshop submission due tomorrow).

**Submission requirements (all 4 must be met):**
1. Deployed devnet Program ID
2. Solana Explorer link showing the program + at least one interaction tx
3. 2-3 sentence description of what the program does
4. Public GitHub repository with the code

**Program requirement (from bounty text):** *"Crie um programa Anchor simples de sua escolha (counter, registro de mensagem, vault básico, ou qualquer outro que demonstre initialize + pelo menos uma instrução de mutação de estado)"* — i.e., an Anchor program with `initialize` + at least one state-mutating instruction. An escrow with a status state machine fits this exactly ("vault básico" with conditional release).

---

## 2. Program purpose

**`solana-listo-escrow`** is an on-chain proof-of-delivery escrow prototype for P2P resale, tied to Patrick's startup Listo.

**The trust problem it addresses:** In marketplace sales, neither side wants to go first. Seller worries "if I ship first, will I be paid?"; buyer worries "if I pay first, will it ship?". This program records who agreed to what, requires the real buyer to confirm delivery on-chain, and requires the real seller to release — all publicly verifiable on Solana Explorer.

**Prototype scope (this build):** State machine only. No real SOL/token transfer. Honest about this in README. Production evolution is documented in §9.

**Why this is a strong submission:** It tells a real product story (Listo) instead of "yet another counter", while staying inside the 1-hour workshop scope. Same code complexity as a counter + increment, but with a believable use case.

---

## 3. Program design

### 3.1 State

```rust
#[account]
pub struct Escrow {
    pub seller: Pubkey,       // 32
    pub buyer: Pubkey,        // 32
    pub amount: u64,          // 8  (lamports; prototype records, does not transfer)
    pub status: EscrowStatus, // 1
    pub bump: u8,             // 1
}

#[derive(AnchorSerialize, AnchorDeserialize, Clone, Copy, PartialEq, Eq)]
pub enum EscrowStatus {
    Pending,
    Delivered,
    Released,
}
```

`INIT_SPACE = 32 + 32 + 8 + 1 + 1 = 74`. Account space = `8 (discriminator) + 74 = 82`.

### 3.2 PDA

Seeds: `[b"escrow", seller.key().as_ref(), buyer.key().as_ref()]`

**Known limitation (document in README):** one active escrow per (seller, buyer) pair. Production uses `[seller, buyer, escrow_id]` — see §9.

### 3.3 Instructions

#### `initialize(amount: u64)` — seller-only, creates escrow
- Accounts:
  - `escrow` — `init`, payer=seller, PDA seeds as above, `bump`
  - `seller` — `Signer`, `mut` (pays rent)
  - `buyer` — `AccountInfo` (referenced for PDA derivation, not a signer)
  - `system_program`
- Body:
  - `escrow.seller = seller.key()`
  - `escrow.buyer = buyer.key()`
  - `escrow.amount = amount`
  - `escrow.status = EscrowStatus::Pending`
  - `escrow.bump = ctx.bumps.escrow` (store canonical bump)

#### `confirm_delivery()` — buyer-only, `Pending → Delivered`
- Accounts:
  - `escrow` — `mut`, PDA seeds + `bump = escrow.bump`
  - `buyer` — `Signer`
  - `seller` — `AccountInfo` (for PDA derivation)
- Body:
  - `require_keys_eq!(escrow.buyer, buyer.key(), UnauthorizedBuyer)`
  - `require!(escrow.status == Pending, InvalidStatus)`
  - `escrow.status = Delivered`

#### `release()` — seller-only, `Delivered → Released`
- Accounts:
  - `escrow` — `mut`, PDA seeds + `bump = escrow.bump`
  - `seller` — `Signer`
  - `buyer` — `AccountInfo` (for PDA derivation)
- Body:
  - `require_keys_eq!(escrow.seller, seller.key(), UnauthorizedSeller)`
  - `require!(escrow.status == Delivered, InvalidStatus)`
  - `escrow.status = Released`

### 3.4 Errors
```rust
#[error_code]
pub enum ErrorCode {
    #[msg("Only the buyer can confirm delivery.")]
    UnauthorizedBuyer,
    #[msg("Only the seller can release the escrow.")]
    UnauthorizedSeller,
    #[msg("Escrow is not in the required status for this instruction.")]
    InvalidStatus,
}
```

### 3.5 Security rules (mandatory — per user's CLAUDE.md solana-builder config)

- **NEVER** `unwrap()` in program code
- **NEVER** use unchecked arithmetic (this program has no arithmetic, but if any is added: `checked_add`/`checked_sub`)
- **ALWAYS** validate owner (Anchor `Account<'info, T>` handles this), signer, PDA
- **ALWAYS** store canonical PDA bump (in `escrow.bump`), use `bump = escrow.bump` on subsequent instructions — do NOT recompute
- Role checks via `require_keys_eq!` (buyer for confirm, seller for release)
- Status transition guards via `require!`

---

## 4. File structure (reference scaffold already in place)

```
solana-listo-escrow/
├── Anchor.toml                                  # ✅ exists — needs Program ID filled after build
├── Cargo.toml                                   # ✅ exists
├── package.json                                 # ✅ exists
├── rust-toolchain.toml                          # ✅ exists (1.89.0)
├── tsconfig.json                                # ✅ exists
├── .gitignore                                   # ✅ exists
├── programs/solana-listo-escrow/
│   ├── Cargo.toml                               # ✅ exists (anchor-lang 1.0.1)
│   └── src/
│       ├── lib.rs                               # ✅ exists — has PLACEHOLDER declare_id!, replace after build
│       ├── state.rs                             # ✅ exists
│       ├── error.rs                             # ✅ exists
│       ├── instructions.rs                      # ✅ exists
│       └── instructions/
│           ├── initialize.rs                    # ✅ exists
│           ├── confirm_delivery.rs              # ✅ exists
│           └── release.rs                       # ✅ exists
│   └── tests/
│       └── test_escrow.rs                       # ✅ exists (LiteSVM happy-path test)
├── scripts/
│   └── interact.js                              # ✅ exists (devnet: init→confirm→release)
└── submission/
    └── .gitkeep                                 # ✅ exists — devnet-artifacts.json generated here
```

### 4.1 Files that need post-build edits

- `programs/solana-listo-escrow/src/lib.rs` — replace placeholder `declare_id!("Fg6PaFpoGXkYsidMpWTK6W2BeZ7FEfcYkg476zPFsLnS")` with the real program ID from `anchor build` output (look for `Program Id:` line or read from `target/idl/solana_listo_escrow.json`).
- `Anchor.toml` — replace both `REPLACE_AFTER_ANCHOR_BUILD` with the same program ID.

### 4.2 Files that need to be written from scratch

- `README.md` — see §7
- `ROADMAP.md` — see §9

---

## 5. Build → test → deploy → interact

### 5.1 Environment (already configured per user)
- Solana CLI: installed
- Anchor (via AVM): installed
- Devnet wallet: `/home/patrickpassos/GitHub/work/solana-zero-to-hero-1/challenge-wallet.json` (already funded with devnet SOL)
- Rust toolchain: 1.89.0 (pinned via `rust-toolchain.toml`)

### 5.2 Build
```bash
anchor build
```
**After this:** extract the Program ID. Two ways:
- `anchor build` prints `Program Id: <ID>` near the end
- Or read `target/idl/solana_listo_escrow.json` → `address` field

Then edit `lib.rs` (`declare_id!`) and `Anchor.toml` (`[programs.localnet]` + `[programs.devnet]`) with that ID. Re-run `anchor build` to regenerate artifacts with the correct ID.

### 5.3 Format + lint
```bash
cargo fmt
cargo clippy -- -W clippy::all
```
No warnings allowed.

### 5.4 Test
```bash
anchor test --skip-local-validator --skip-deploy
```
This runs `cargo test` (per `Anchor.toml` `[scripts] test = "cargo test"`). The LiteSVM test in `tests/test_escrow.rs` exercises the full happy path: `initialize → confirm_delivery → release`, asserting status transitions `Pending → Delivered → Released`.

**Test must pass.** If it fails, do NOT proceed to deploy — fix the program first.

### 5.5 Deploy to devnet
```bash
anchor deploy
```
Uses `[provider] cluster = "Devnet"` and the funded challenge wallet. Prints the deploy signature and confirms the program ID.

### 5.6 Interact on devnet
```bash
npm install          # if node_modules not present
anchor run interact  # runs node scripts/interact.js
```
`interact.js` does:
1. Generates a random buyer keypair
2. Derives escrow PDA from `[seller, buyer]` seeds (seller = provider wallet)
3. Calls `initialize(1_000_000)` — tx 1
4. Calls `confirmDelivery()` signed by buyer — tx 2
5. Calls `release()` signed by seller — tx 3
6. Fetches final escrow state
7. Writes `submission/devnet-artifacts.json` with all signatures + Explorer URLs
8. Prints the report to stdout

**Capture the JSON output** — you'll paste its fields into README.md.

---

## 6. Solana Explorer links (for submission)

From `submission/devnet-artifacts.json`, build these links (the script already formats them):
- Program: `https://explorer.solana.com/address/<PROGRAM_ID>?cluster=devnet`
- Initialize tx: `https://explorer.solana.com/tx/<INIT_SIG>?cluster=devnet`
- Confirm delivery tx: `https://explorer.solana.com/tx/<CONFIRM_SIG>?cluster=devnet`
- Release tx: `https://explorer.solana.com/tx/<RELEASE_SIG>?cluster=devnet`

All four go in README.md under "Submission checklist".

---

## 7. README.md (write this exactly, filling placeholders)

```markdown
# solana-listo-escrow

On-chain proof-of-delivery escrow for P2P resale — a Solana prototype for **Listo**, an agent-friendly marketplace solving unreliable OLX/Facebook Marketplace shipping.

## What it does

Listo Escrow is a proof-of-delivery prototype for P2P marketplace sales. A seller initializes an escrow naming the buyer and amount; the buyer confirms delivery on-chain; the seller then releases the escrow. It demonstrates how Solana can guarantee funds reach the right party in resale — the core trust problem my startup Listo is solving.

## Instructions

| Instruction | Caller | State transition |
|---|---|---|
| `initialize(amount)` | seller | (none) → `Pending` |
| `confirm_delivery()` | buyer only | `Pending` → `Delivered` |
| `release()` | seller only | `Delivered` → `Released` |

## Known limitation

This prototype records the deal and delivery on-chain but does **not** move real SOL. It also does not handle a malicious buyer who refuses to confirm delivery after receiving goods. Production solutions are documented in [ROADMAP.md](ROADMAP.md): timeout-based auto-release via Solana's `Clock` sysvar, carrier-oracle delivery confirmation (core to Listo's shipping integration), and an arbitration/dispute path.

## Local commands

```bash
anchor build
cargo test
npm install
anchor deploy
anchor run interact
```

## Submission checklist

- Program ID: `<FILL FROM devnet-artifacts.json>`
- Program on Explorer: `<FILL deployExplorer>`
- Initialize tx: `<FILL initializeExplorer>`
- Confirm delivery tx: `<FILL confirmDeliveryExplorer>`
- Release tx: `<FILL releaseExplorer>`
- Public GitHub repository: https://github.com/patrickpassosb/solana-listo-escrow
```

---

## 8. ROADMAP.md (write this exactly)

See §9 below — it is the content of ROADMAP.md.

---

## 9. Production evolution (contents of ROADMAP.md)

```markdown
# ROADMAP — solana-listo-escrow production evolution

This prototype ships a state-machine-only escrow. The production version for Listo evolves the same program structure. Each item below is an isolated change — not a rewrite.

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
**Production:** Loggi/Jadlog/Correios signs a delivery confirmation that is submitted on-chain (either via a carrier-authorized `confirm_delivery` variant, or via an oracle program that the escrow reads). This is core to Listo's shipping integration — the carrier that ships the item also attests it arrived.
**Why:** removes buyer's ability to lie about delivery. Strongest trust signal for marketplace resale.

## 5. Cancel + dispute + arbitration

**Today:** no way out of `Pending` except `confirm_delivery`.
**Production:** add `cancel()` (seller-only, `Pending → Cancelled`, refunds buyer in #1 version). Add `dispute()` (buyer-only, `Delivered → Disputed`). Add `resolve_dispute()` (arbitrator-only, `Disputed → Released` or `Disputed → Refunded`). Add `arbitrator: Pubkey` to state.
**Why:** high-value items need a human escape hatch.

## 6. Multiple parallel escrows

**Today:** PDA seeds `[seller, buyer]` — one active escrow per pair.
**Production:** seeds `[seller, buyer, escrow_id]` with `escrow_id: u64` counter on a per-seller registry account. Allows repeat customers and multi-item sales.
**Why:** production reality — same pair transacts more than once.

## 7. Token support (not just SOL)

**Today:** `amount: u64` is just a number.
**Production:** add `token_mint: Pubkey` to state. Use SPL Token program for lock/release instead of System program. Enables USDC payments, which is what most marketplace resale wants.
**Why:** buyers don't want to pay in volatile SOL.

## Migration note

Solana programs are typically redeployed fresh for production (new program ID, new account space). Production Listo escrow will be a new program that ports the state machine and validation patterns from this prototype. The reusable assets are: the `Pending → Delivered → Released` state machine, the role-check patterns, the PDA derivation logic, the LiteSVM test scaffolding, and the interact script structure.
```

---

## 10. Git + GitHub push

```bash
git init
git add .
git commit -m "Initial commit: solana-listo-escrow devnet prototype"
git branch -M main
git remote add origin git@github.com:patrickpassosb/solana-listo-escrow.git
git push -u origin main
```

**If the repo doesn't exist on GitHub yet:** create it first via `gh repo create patrickpassosb/solana-listo-escrow --public --source=. --push` (single command that creates + pushes).

**Before committing, verify these are NOT in the commit:**
- `target/` (gitignored ✅)
- `node_modules/` (gitignored ✅)
- `.env` (gitignored ✅)
- `../solana-zero-to-hero-1/challenge-wallet.json` (outside this repo, won't be committed — but double-check it's never copied in)

---

## 11. Final submission checklist (verify before telling user "done")

- [ ] `anchor build` succeeds with no errors
- [ ] `cargo fmt` — no diff
- [ ] `cargo clippy -- -W clippy::all` — zero warnings
- [ ] `cargo test` — LiteSVM test passes (init → confirm → release)
- [ ] `anchor deploy` to devnet succeeds
- [ ] `anchor run interact` — 3 txs confirmed, `submission/devnet-artifacts.json` written
- [ ] `README.md` filled with real Program ID + 4 Explorer links + description + known limitation
- [ ] `ROADMAP.md` written with §9 content
- [ ] GitHub repo created and pushed: `github.com/patrickpassosb/solana-listo-escrow`
- [ ] No secrets committed (wallet JSON is outside repo; .env gitignored)
- [ ] All 4 bounty requirements met:
  - [ ] Devnet Program ID ✅
  - [ ] Explorer link (program + tx) ✅
  - [ ] 2-3 sentence description ✅
  - [ ] Public GitHub repo ✅

---

## 12. Done definition

The task is done when:
1. `submission/devnet-artifacts.json` exists with real signatures
2. README.md has clickable Explorer links that resolve to real devnet transactions
3. GitHub repo URL is live and public
4. User can paste the 4 items into the Superteam submission form and submit

Report back to the user with: Program ID, 4 Explorer links, GitHub URL, and a 2-3 sentence description they can paste into the submission form.
