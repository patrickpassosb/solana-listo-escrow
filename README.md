# solana-listo-escrow

On-chain proof-of-delivery escrow for P2P resale -- a Solana prototype for **Listo**, an agent-friendly marketplace solving unreliable OLX/Facebook Marketplace shipping.

## What it does

Listo Escrow is a proof-of-delivery prototype for P2P marketplace sales. A seller initializes an escrow naming the buyer and amount; the buyer confirms delivery on-chain; the seller then releases the escrow. It demonstrates how Solana can guarantee funds reach the right party in resale -- the core trust problem my startup Listo is solving.

## Instructions

| Instruction | Caller | State transition |
|---|---|---|
| `initialize(amount)` | seller | (none) -> `Pending` |
| `confirm_delivery()` | buyer only | `Pending` -> `Delivered` |
| `release()` | seller only | `Delivered` -> `Released` |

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

- Program ID: `4fDJEKebxR87iBWnFsQD4KT6fNNbqyUsZKB4bqR8hT3q`
- Program on Explorer: https://explorer.solana.com/address/4fDJEKebxR87iBWnFsQD4KT6fNNbqyUsZKB4bqR8hT3q?cluster=devnet
- Initialize tx: https://explorer.solana.com/tx/2frvR6PQifM1XdPdJBKBT8rJCC1565cv4QjFKbi39H8VyvgQef28zREroHkxyLPeXy5rMy6XyWqvwsLLd5U4maoE?cluster=devnet
- Confirm delivery tx: https://explorer.solana.com/tx/48iSnJmPj2bAT1fsdZvnPZqXD4tRXKp93kqm6x6S2NJ92LYHeCVp9wwJYY6jjGQCcQAHCSxmeYChc7zkiT7of26z?cluster=devnet
- Release tx: https://explorer.solana.com/tx/2fccnGjYfvjPDvbr7Kuefg6S8ZD3qV6ryxaDseZ7YULVna5UAiRJm9LBVPUSCTEYFE85bd4pgEJxAVxnsU2fiReV?cluster=devnet
- Public GitHub repository: https://github.com/patrickpassosb/solana-listo-escrow
