# Contributor testing guide

## Prerequisites

- Rust toolchain pinned in `rust-toolchain.toml` (with `wasm32v1-none` target for WASM builds).
- `make`, `jq`, and the Stellar CLI (`stellar`) for optimization and deployment scripts.

## Fast local loop

```bash
make test                 # cargo test --workspace
cargo test -p circle      # one crate
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

## WASM build verification

```bash
make build                # cargo build --target wasm32v1-none --release
make optimize             # requires stellar CLI
```

## Test layout by package

| Package | Focus |
|---|---|
| `packages/circle` | Contribution rounds, payouts, pauses, disputes, deadlines |
| `packages/circle-factory` | Canonical deployments, rate limits, protocol config propagation |
| `packages/common` | Math, TTL helpers, events, reentrancy guard |
| `packages/treasury` | Admin roles, deposits, withdrawals, rescue |
| `packages/staking`, `packages/governance*` | Stake accounting, proposals, delegation, vote snapshots |
| `packages/escrow-swap` | Atomic swaps and dispute resolution |

## Writing effective contract tests

- Use `Env::default()` with `mock_all_auths()` for setup, and `mock_all_auths_allowing_non_root_auth()` only when testing role-gated calls where specific `require_auth` must be exercised.
- Assert typed `Result` errors (`Err(Ok(Error::...))`) instead of panics whenever the entry point returns `Result`.
- Pin numeric error codes in `test::errors::error_codes_are_pinned` before changing `errors.rs`.
- Use `test_snapshots` fixtures to catch unintended WASM/host event changes.
- Test boundary ledgers (`deadline`, `grace_period`, `TTL`) with `env.ledger().with_mut(...)`.

## Before opening a PR

1. Run `make test`, `cargo fmt --all -- --check`, and `cargo clippy --workspace --all-targets --all-features -- -D warnings`.
2. Run `make build` if your change affects contract storage, types, or exported functions.
3. Update `docs/ERRORS.md` and `docs/CONTRACT.md` when error codes or privileged entry points change.
4. Include a focused test for every bug fix and state-transition change.
