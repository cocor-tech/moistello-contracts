# Deployment Configuration Reference

Field-by-field reference for the factory deploy parameters, so operators can
validate a config before deployment instead of discovering mistakes on-chain.

Source of truth: `CircleConfig` in
[`packages/circle-factory/src/types.rs`](../packages/circle-factory/src/types.rs),
validated in `deploy_circle`
([`packages/circle-factory/src/contract.rs`](../packages/circle-factory/src/contract.rs))
and again in the circle constructor
([`packages/circle/src/contract.rs`](../packages/circle/src/contract.rs)).
If this page and the code ever disagree, the code wins — please fix this page.

## What the factory enforces

`deploy_circle` rejects the whole config with `FactoryError::InvalidConfig`
(code 7) when any of these hold:

| Rule | Rejected when |
| --- | --- |
| `max_members` | `< 2` |
| `contribution_amount` | `<= 0` |
| `total_rounds` | `== 0` |
| `payout_type` | `> 3` |

Deployment also requires organizer authorization, an unpaused factory, a set
WASM hash, and a configured `FactoryConfig` (treasury, reputation registry,
fee). Every other field below is **accepted as given** — the factory does not
range-check it, so the "valid range" column separates what is enforced from
what the circle contract later assumes. Values outside the assumed range do
not fail deployment; they change circle behaviour, sometimes silently.

## `CircleConfig` fields

| Field | Type | Meaning | Valid range |
| --- | --- | --- | --- |
| `organizer` | `Address` | Circle organizer; must authorize the deployment. | Any address that can sign. |
| `token` | `Address` | SEP-41 token used for contributions, collateral, and payouts. | Deployed token contract address. Not validated by the factory — a wrong address deploys fine and fails later at transfer time. |
| `name` | `String` | Human-readable circle name, stored in the registry entry. | Any string; empty is accepted. |
| `contribution_amount` | `i128` | Exact amount each member contributes per round, in token base units. | **Enforced `> 0`.** |
| `max_members` | `u32` | Member cap for the circle. | **Enforced `>= 2`.** No upper bound is enforced. |
| `payout_type` | `u32` | Payout resolution mode (see table below). | **Enforced `0..=3`.** |
| `total_rounds` | `u32` | Number of contribution/payout rounds. | **Enforced `>= 1`.** No upper bound is enforced. |
| `contribution_deadline_seconds` | `u64` | Window after round start in which a contribution counts as on time. | `0` disables the deadline check (contributions are then judged by the grace period only). |
| `min_moi_score` | `u32` | Minimum reputation (Moi) score required to join. | `0` = no reputation gate. |
| `collateral_amount` | `i128` | Collateral each member locks on join, in token base units. | `> 0` enables collateral; `0` (or negative) disables it — no transfer is attempted. |
| `penalty_bps` | `u32` | Late-contribution penalty in basis points (100 bps = 1%). | `0` = no penalty. Values above `10000` are not rejected; the penalty calculation is applied as given, so keep it `<= 10000`. |
| `grace_period_seconds` | `u64` | Extra window after the deadline before a contribution counts as late when no deadline is set. | `0` disables the grace window. |
| `max_strikes` | `u32` | Missed/late strikes at which a member is marked defaulted (`strikes >= max_strikes`). | Use `>= 1`; `0` means the first strike check already satisfies `strikes >= 0`. Not enforced. |
| `slug` | `String` | URL-style identifier; part of the canonical deployment salt, so the same config + slug cannot be deployed twice. | Any string; change the slug to deploy an otherwise identical circle again. |
| `max_withdrawal_per_tx` | `i128` | Largest single treasury withdrawal the organizer may request. | `> 0` enables the cap; `0` (or negative) = no per-transaction cap. |
| `daily_withdrawal_limit` | `i128` | Maximum treasury withdrawal per rolling UTC day. | `> 0` enables the cap; `0` (or negative) = no daily cap. |
| `min_duration_seconds` | `u64` | Minimum elapsed circle duration before a payout may run. | `0` = no minimum duration. |

### `payout_type` values

Defined in `packages/circle/src/types.rs`:

| Value | Constant | Mode |
| --- | --- | --- |
| `0` | `PAYOUT_RANDOM` | Random recipient |
| `1` | `PAYOUT_FIXED` | Fixed rotation order |
| `2` | `PAYOUT_AUCTION` | Auction |
| `3` | `PAYOUT_VOTE` | Member vote |

## Operator pre-deployment checklist

1. `max_members >= 2`, `contribution_amount > 0`, `total_rounds >= 1`,
   `payout_type` in `0..=3` — otherwise deployment reverts with
   `InvalidConfig` (7) before any gas is spent on deployment.
2. Confirm `token` is the intended SEP-41 contract on this network; the
   factory cannot check this for you.
3. Decide each `0` deliberately: deadline, grace period, reputation gate,
   collateral, penalty, withdrawal caps, and minimum duration are all
   "0 = feature off", not "0 = safest".
4. Keep `penalty_bps <= 10000` and `max_strikes >= 1`; neither is enforced.
5. Pick a unique `slug` per deployment of an otherwise identical config;
   redeploying the exact same config is rejected as a duplicate canonical
   deployment (`CircleDeployFailed`, code 6).
6. Confirm the factory is initialized, unpaused, has a WASM hash, and has
   `FactoryConfig` set — missing protocol config reverts with
   `FactoryConfigNotSet` (9) before the rate-limit counter is charged.

## Regression coverage

Boundary and failure cases for the enforced rules live in
`packages/circle-factory/src/test.rs`:

- `test_deploy_circle_accepts_boundary_minimum_config` — smallest valid
  config (`max_members = 2`, `contribution_amount = 1`, `total_rounds = 1`,
  `payout_type = 3`) deploys.
- `test_deploy_circle_accepts_every_payout_type` — `payout_type` `0..=3`
  all deploy.
- `test_deploy_circle_rejects_each_invalid_boundary` — `max_members` 0/1,
  `contribution_amount` 0/-1, `total_rounds` 0, `payout_type` 4/`u32::MAX`
  each revert with `InvalidConfig` and deploy nothing.
