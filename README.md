# NIGHTFALL

**An open financial operating system for autonomous agents, protocols, and businesses.**

NIGHTFALL coordinates financial intelligence, risk, treasury policy, execution, settlement and accounting. Its core primitive is the **Proof-Carrying Payment (PCP)**: a payment paired with a machine-readable record of intent, quote, risk assessment, policy decision and settlement state.

> Early development. The first milestone is a deterministic simulated payment-decision pipeline. It does not custody funds, sign transactions or broadcast transactions.

## Workspace

- `crates/nightfall-types` — chain-agnostic financial primitives and PCP contracts.
- `crates/nightfall-engine` — deterministic quote, risk, policy and receipt pipeline.
- `apps/nightfall-cli` — runnable demonstration and JSON output.
- `apps/nightfall-api` — HTTP health check and demo receipt endpoint.
- `schema/` — versioned JSON Schemas.
- `render.yaml` — Render web-service Blueprint.

## Run

Requires stable Rust 1.85+.

```bash
cargo fmt --all
cargo test --workspace
cargo run -p nightfall-cli -- demo
cargo run -p nightfall-cli -- demo --json
cargo run -p nightfall-api
```

The API exposes `GET /health` and `POST /v1/demo/pcp`.

## Trust and safety boundaries

- Simulation only: no private keys, wallet connections, signing or transaction broadcasting.
- Integer atomic units; no floating-point arithmetic for amounts.
- Chain and asset identity are explicit. A symbol is not a globally unique asset identifier.
- Risk and policy are deterministic code paths, not LLM decisions.
- Evidence distinguishes observed, corroborated and cryptographically verified claims.
- The receipt SHA-256 digest detects mutation; it is not a signature, issuer authentication or blockchain proof.
- A simulated decision is not settlement or proof of funds transfer.

## Multi-chain

The domain model is chain-agnostic. EVM and Solana adapters will be separate implementations behind explicit boundaries. The first milestone deliberately has no chain SDK dependency and cannot submit a transaction.

## Deployment

The Render Blueprint targets the HTTP API in simulation mode. Review the actual resource plan and pricing before approving deployment; free-plan availability and limits can change.

## License

Apache-2.0.
