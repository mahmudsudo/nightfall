# NIGHTFALL architecture (initial milestone)

## Trust boundaries

The first release is a deterministic simulation. It does not connect to wallets, hold keys, sign transactions, broadcast transactions, or claim that a simulated result is settlement.

## Proof-Carrying Payment lifecycle

`PaymentIntent -> FinancialQuote -> RiskAssessment -> ExecutionPolicy -> ExecutionDecision -> simulated settlement -> PaymentReceipt`.

Every stage is represented as typed data. Policy evaluation is deterministic Rust code and cannot be delegated to an LLM. A receipt includes the intent, quote, risk result, policy decision, settlement state, and SHA-256 integrity digest.

## Evidence semantics

- `observed`: a source reported a value.
- `corroborated`: independent sources agree (not yet produced by the demo provider).
- `cryptographically_verified`: a claim is verified against a cryptographic commitment or trusted chain state (not produced by the demo provider).

The demo only emits `observed` evidence. A digest detects accidental or malicious mutation of the serialized receipt; it does not authenticate the issuer or prove a blockchain event.

## Multi-chain boundary

`ChainId` and `AssetId` are explicit and chain-scoped. EVM and Solana adapters will implement separate interfaces in later milestones. No chain SDK is included in this first vertical slice, preventing accidental transaction submission.

## API

- `GET /health`
- `POST /v1/demo/pcp` — creates a new simulated receipt.

The API binds to `0.0.0.0:8080` by default. Set `NIGHTFALL_BIND` to override the listen address.

## Next engineering gates

1. Compile and run the workspace CI on GitHub Actions.
2. Add caller-supplied intents with strict schema validation and idempotency.
3. Add provider interfaces, source freshness limits, and deterministic quote/risk fixtures.
4. Add chain-specific adapter traits before introducing EVM or Solana SDKs.
5. Add signatures and key isolation only after a formal threat model and review.
