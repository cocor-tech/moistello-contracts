# Privileged entry points and arithmetic audit

## Circle factory authorization (#865)

| Entry point | Required role | Notes |
|---|---|---|
| `init`, `init_with_config` | one-time initializer | Rejects re-initialization and zero addresses. |
| `set_fee_config`, `set_factory_config` | stored `admin` | `admin.require_auth()` plus `admin == stored admin`; applies to later deployments only. |
| `pause`, `unpause` | stored `admin` | Guards deployments and configuration changes while paused. |
| `deploy_circle` | `config.organizer` | Organizer authorizes; factory authorizes itself only to propagate protocol config into the new circle. |
| `configure_from_factory` (circle) | recorded factory address only | Propagated config cannot be supplied by a foreign caller. |

All read-only getters (`get_circles`, `get_circle_config`, `get_circle_count`, `get_fee_config`, `get_rate_limit_config`) are intentionally open; they disclose no privileged state mutation.

## Checked arithmetic (#864)

Counters, rate-limit buckets, and balance/fee math use checked or saturating arithmetic (`checked_add`, `checked_sub`, `checked_mul`, `checked_div`) and return typed errors rather than panicking on overflow or division by zero. `deploy_circle` validates `rate_limit_period_secs > 0` whenever a nonzero organizer limit is configured, so the period division cannot divide by zero.
