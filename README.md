# SulongCredit TrustMesh

A Soroban microloan escrow network for transparent borrower requests, lender funding, repayment schedules, and portable credit history.

## Problem

Small Filipino borrowers often rely on predatory lenders because formal lenders do not have trusted, low-cost credit data. Borrowers need fair credit while lenders need immutable terms and repayment visibility.

## How It Works

Borrowers create loan requests with principal, term, purpose hash, and repayment wallet. Lenders fund escrow, the contract disburses principal after acceptance, and repayments update outstanding balance plus borrower credit receipts.

## How It Uses Stellar

- Soroban contract: `contracts/MicroloanEscrow`
- Stellar testnet RPC: `https://soroban-testnet.stellar.org`
- Asset plan: PHPC loan principal and repayment via SAC
- Contract functions: `create_loan_request`, `fund_loan`, `disburse_principal`, `record_repayment`, `get_loan`
- Standards: SEP-0041, SEP-0010, SEP-0048, MPP Channel, CAP-0058

## Track

Track 3 DeFi, Stablecoins & Real-World Assets

## Tech Stack

- Framework: Next.js App Router
- Language: TypeScript, Rust
- Stellar SDK: `@stellar/stellar-sdk`
- Contract SDK: `soroban-sdk`
- Network: Stellar testnet

## Setup & Run

```powershell
npm install
npm run dev
```

## Build

```powershell
npm run build
```

## Contract Test

```powershell
cd contracts/MicroloanEscrow
cargo test
```

## Transaction Smoke Test

```powershell
npm run test:tx
```

The smoke test creates two Stellar testnet accounts, funds them through Friendbot, sends `1 XLM`, and writes `TRANSACTION_TEST_RESULT.json`.

## Network Details

- Network: testnet
- RPC URL: `https://soroban-testnet.stellar.org`
- Horizon URL: `https://horizon-testnet.stellar.org`
- Contract ID: not deployed yet; source included
- Asset issuers: PHPC loan asset is modeled as a SAC-ready stablecoin

## Team

- iwanqnalangtalagabatakonagcode — @iwanqnalangtalagabatakonagcode

## License

MIT
