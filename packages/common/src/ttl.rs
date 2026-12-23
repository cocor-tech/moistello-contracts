//! TTL (time-to-live) extension helpers shared by all Moistello contracts.
//!
//! Soroban archives persistent and instance entries once their TTL expires,
//! so any contract that reads or writes them must keep extending that TTL.
//! The thresholds below are documented in `docs/TTL.md`.

use soroban_sdk::{Env, IntoVal, Val};

/// Approximate ledgers per day at the ~5 second network ledger close time.
pub const LEDGERS_PER_DAY: u32 = 17_280;

/// Persistent entries are extended once fewer than 30 days remain, back to 90 days.
pub const PERSISTENT_TTL_THRESHOLD: u32 = 30 * LEDGERS_PER_DAY;
pub const PERSISTENT_TTL_EXTEND_TO: u32 = 90 * LEDGERS_PER_DAY;

/// Instance storage is extended once fewer than 7 days remain, back to 30 days.
pub const INSTANCE_TTL_THRESHOLD: u32 = 7 * LEDGERS_PER_DAY;
pub const INSTANCE_TTL_EXTEND_TO: u32 = 30 * LEDGERS_PER_DAY;

/// True when a persistent entry's remaining TTL is below the extension threshold.
pub fn should_extend_persistent(remaining_ledgers: u32) -> bool {
    remaining_ledgers < PERSISTENT_TTL_THRESHOLD
}

/// True when the instance entry's remaining TTL is below the extension threshold.
pub fn should_extend_instance(remaining_ledgers: u32) -> bool {
    remaining_ledgers < INSTANCE_TTL_THRESHOLD
}

/// Extends the TTL of a persistent entry.
///
/// No-op when the entry is absent, because `extend_ttl` traps the host on a missing key.
pub fn extend_persistent<K: IntoVal<Env, Val>>(env: &Env, key: &K) {
    let persistent = env.storage().persistent();
    if persistent.has(key) {
        persistent.extend_ttl(key, PERSISTENT_TTL_THRESHOLD, PERSISTENT_TTL_EXTEND_TO);
    }
}

/// Extends the TTL of the contract instance entry and its code.
pub fn extend_instance(env: &Env) {
    env.storage()
        .instance()
        .extend_ttl(INSTANCE_TTL_THRESHOLD, INSTANCE_TTL_EXTEND_TO);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persistent_threshold_extends_only_below_boundary() {
        assert!(should_extend_persistent(0));
        assert!(should_extend_persistent(PERSISTENT_TTL_THRESHOLD - 1));
        assert!(!should_extend_persistent(PERSISTENT_TTL_THRESHOLD));
        assert_eq!(PERSISTENT_TTL_EXTEND_TO, 90 * LEDGERS_PER_DAY);
    }

    #[test]
    fn instance_threshold_extends_only_below_boundary() {
        assert!(should_extend_instance(INSTANCE_TTL_THRESHOLD - 1));
        assert!(!should_extend_instance(INSTANCE_TTL_THRESHOLD));
        assert_eq!(INSTANCE_TTL_EXTEND_TO, 30 * LEDGERS_PER_DAY);
    }

    #[test]
    fn repeated_persistent_bumps_keep_state_alive_without_trapping_on_missing_key() {
        let env = Env::default();
        let key = soroban_sdk::symbol_short!("state");
        extend_persistent(&env, &key); // absent key is a no-op

        env.storage().persistent().set(&key, &1u32);
        for _ in 0..3 {
            extend_persistent(&env, &key);
            assert_eq!(env.storage().persistent().get::<_, u32>(&key), Some(1u32));
        }
    }
}
