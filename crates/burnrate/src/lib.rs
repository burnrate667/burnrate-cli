//! Record Soroban test-environment resource usage per named scenario.
//!
//! Add it as a dev-dependency of your contract crate, then call [`record`]
//! right after the contract invocation you want to measure:
//!
//! ```
//! use soroban_sdk::{contract, contractimpl, Env};
//!
//! #[contract]
//! struct Hello;
//!
//! #[contractimpl]
//! impl Hello {
//!     pub fn hello() -> u32 {
//!         1
//!     }
//! }
//!
//! # fn main() {
//! let env = Env::default();
//! let client = HelloClient::new(&env, &env.register(Hello, ()));
//! client.hello();
//! # let dir = std::env::temp_dir().join("burnrate-doctest");
//! # std::env::set_var("BURNRATE_DIR", &dir);
//! burnrate::record(&env, "hello");
//! # }
//! ```
//!
//! Each call writes `<scenario>.json`, which the `burnrate` CLI turns into
//! baselines, comparisons and reports. Output location, in order of
//! preference: `$BURNRATE_DIR`, `$CARGO_TARGET_DIR/burnrate`, then
//! `target/burnrate` next to the nearest `Cargo.lock`. Use absolute paths in
//! the two variables: tests run with the crate directory as working directory.
//!
//! The numbers come from `env.cost_estimate()`, which covers the last
//! top-level invocation only. Register the compiled Wasm (not the native
//! contract type) for VM instantiation and Wasm execution costs to be
//! included.

use burnrate_core::model::is_valid_scenario;
use soroban_sdk::testutils::{budget::ContractCostType, Ledger as _};
use soroban_sdk::Env;
use std::path::{Path, PathBuf};

pub use burnrate_core;
pub use burnrate_core::{CostType, Measurement};

/// Reads the resources of the last top-level invocation in `env`.
///
/// Call it immediately after the invocation: any host work done in between is
/// added to the cost type breakdown.
///
/// The resource and fee fields come from `env.cost_estimate().resources()` and
/// `fee()`. The `cost_types` breakdown comes from `budget()`, which meters all
/// host work since the invocation started, test harness work included, so its
/// CPU total can be larger than `cpu_insns`. Use it to see which cost types
/// dominate, not as an exact split of `cpu_insns`.
///
/// # Panics
///
/// Panics if `scenario` is not a valid name (see
/// [`is_valid_scenario`](burnrate_core::model::is_valid_scenario)) or if there
/// was no invocation yet.
pub fn measure(env: &Env, scenario: &str) -> Measurement {
    assert!(
        is_valid_scenario(scenario),
        "burnrate: invalid scenario name {scenario:?} (use 1-100 of A-Z a-z 0-9 - _ .)"
    );
    let estimate = env.cost_estimate();
    // Read the budget first so nothing below can add to it.
    let budget = estimate.budget();
    let mut wasm = false;
    let mut cost_types = Vec::new();
    for cost_type in ContractCostType::VARIANTS {
        let tracker = budget.tracker(cost_type);
        if tracker.cpu == 0 && tracker.mem == 0 {
            continue;
        }
        wasm |= cost_type == ContractCostType::WasmInsnExec;
        cost_types.push(CostType {
            name: cost_type.name().to_string(),
            cpu_insns: tracker.cpu,
            mem_bytes: tracker.mem,
        });
    }
    cost_types.sort_by(|a, b| b.cpu_insns.cmp(&a.cpu_insns).then(a.name.cmp(&b.name)));

    let resources = estimate.resources();
    let fee = estimate.fee();
    let rent = fee.persistent_entry_rent + fee.temporary_entry_rent;
    Measurement {
        scenario: scenario.to_string(),
        cpu_insns: resources.instructions.max(0) as u64,
        mem_bytes: resources.mem_bytes.max(0) as u64,
        read_entries: resources
            .memory_read_entries
            .saturating_add(resources.disk_read_entries),
        write_entries: resources.write_entries,
        read_bytes: resources.disk_read_bytes,
        write_bytes: resources.write_bytes,
        events_bytes: resources.contract_events_size_bytes,
        tx_size: None,
        resource_fee: Some(fee.total - rent),
        rent_fee: Some(rent),
        wasm: Some(wasm),
        sdk_version: sdk_version(),
        protocol: Some(env.ledger().get().protocol_version),
        cost_types,
    }
}

/// Measures the last invocation and writes it to the Burnrate output directory.
/// Returns the measurement.
///
/// # Panics
///
/// As [`measure`], and when the file cannot be written.
pub fn record(env: &Env, scenario: &str) -> Measurement {
    record_to(env, scenario, &output_dir())
}

/// Like [`record`] with an explicit output directory.
pub fn record_to(env: &Env, scenario: &str, dir: &Path) -> Measurement {
    let m = measure(env, scenario);
    std::fs::create_dir_all(dir).expect("burnrate: cannot create output directory");
    let path = dir.join(format!("{scenario}.json"));
    let mut text = serde_json::to_string_pretty(&m).expect("burnrate: serialize");
    text.push('\n');
    std::fs::write(&path, text).expect("burnrate: cannot write measurement");
    m
}

/// RAII guard returned by [`scenario`] and [`scenario_to`] that records the
/// last top-level invocation when dropped.
///
/// Nothing is written if the current thread is unwinding from a panic
/// (`std::thread::panicking()`).
#[must_use = "bind the guard to a variable (e.g. `let _g = burnrate::scenario(&env, \"name\");`) so it drops after the invocation"]
pub struct ScenarioGuard<'a> {
    env: &'a Env,
    scenario: String,
    dir: Option<PathBuf>,
}

impl Drop for ScenarioGuard<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }
        match &self.dir {
            Some(dir) => {
                let _ = record_to(self.env, &self.scenario, dir);
            }
            None => {
                let _ = record(self.env, &self.scenario);
            }
        }
    }
}

/// Returns a [`ScenarioGuard`] that calls [`record`] on drop unless the thread
/// is panicking.
///
/// ```
/// use soroban_sdk::{contract, contractimpl, Env};
///
/// #[contract]
/// struct Hello;
///
/// #[contractimpl]
/// impl Hello {
///     pub fn hello() -> u32 {
///         1
///     }
/// }
///
/// # fn main() {
/// let env = Env::default();
/// # let dir = std::env::temp_dir().join("burnrate-guard-doctest");
/// # std::env::set_var("BURNRATE_DIR", &dir);
/// let _guard = burnrate::scenario(&env, "hello_guard");
/// let client = HelloClient::new(&env, &env.register(Hello, ()));
/// client.hello();
/// # }
/// ```
///
/// # Panics
///
/// Panics immediately if `scenario` is not a valid scenario name.
pub fn scenario<'a>(env: &'a Env, scenario: &str) -> ScenarioGuard<'a> {
    assert!(
        is_valid_scenario(scenario),
        "burnrate: invalid scenario name {scenario:?} (use 1-100 of A-Z a-z 0-9 - _ .)"
    );
    ScenarioGuard {
        env,
        scenario: scenario.to_string(),
        dir: None,
    }
}

/// Like [`scenario`] with an explicit output directory.
///
/// # Panics
///
/// Panics immediately if `scenario` is not a valid scenario name.
pub fn scenario_to<'a>(env: &'a Env, scenario: &str, dir: impl Into<PathBuf>) -> ScenarioGuard<'a> {
    assert!(
        is_valid_scenario(scenario),
        "burnrate: invalid scenario name {scenario:?} (use 1-100 of A-Z a-z 0-9 - _ .)"
    );
    ScenarioGuard {
        env,
        scenario: scenario.to_string(),
        dir: Some(dir.into()),
    }
}

/// Where measurements are written.
pub fn output_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("BURNRATE_DIR") {
        return PathBuf::from(d);
    }
    if let Some(d) = std::env::var_os("CARGO_TARGET_DIR") {
        return PathBuf::from(d).join("burnrate");
    }
    let start = project_dir();
    match find_lock(&start) {
        Some(lock) => lock.with_file_name("target").join("burnrate"),
        None => start.join("target").join("burnrate"),
    }
}

/// The directory of the crate under test (cargo sets this while testing).
fn project_dir() -> PathBuf {
    std::env::var_os("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_default()
}

fn find_lock(start: &Path) -> Option<PathBuf> {
    start
        .ancestors()
        .map(|dir| dir.join("Cargo.lock"))
        .find(|lock| lock.is_file())
}

/// The `soroban-sdk` version of the project under test, from its `Cargo.lock`.
///
/// This is read at run time because a build script of a dependency cannot see
/// the lock file of the workspace that uses it.
fn sdk_version() -> Option<String> {
    let lock = find_lock(&project_dir())?;
    version_in_lock(&std::fs::read_to_string(lock).ok()?, "soroban-sdk", "30.")
}

fn version_in_lock(lock: &str, name: &str, major_prefix: &str) -> Option<String> {
    let wanted = format!("name = \"{name}\"");
    let mut lines = lock.lines();
    while let Some(line) = lines.next() {
        if line.trim() != wanted {
            continue;
        }
        let version = lines
            .next()?
            .trim()
            .strip_prefix("version = \"")?
            .strip_suffix('"')?;
        if version.starts_with(major_prefix) {
            return Some(version.to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{contract, contractimpl};

    #[contract]
    struct Counter;

    #[contractimpl]
    impl Counter {
        pub fn bump(env: Env) -> u32 {
            let n: u32 = env.storage().persistent().get(&1u32).unwrap_or(0) + 1;
            env.storage().persistent().set(&1u32, &n);
            n
        }
    }

    fn bumped() -> Env {
        let env = Env::default();
        let id = env.register(Counter, ());
        CounterClient::new(&env, &id).bump();
        env
    }

    #[test]
    fn records_a_measurement_file() {
        let env = bumped();
        let dir = std::env::temp_dir().join(format!("burnrate-test-{}", std::process::id()));
        let m = record_to(&env, "counter_bump", &dir);
        assert!(m.cpu_insns > 0);
        assert!(m.write_entries >= 1);
        assert!(m.write_bytes > 0);
        assert!(m.resource_fee.unwrap() > 0);
        assert!(m.rent_fee.unwrap() > 0);
        assert_eq!(m.wasm, Some(false));
        assert!(m.sdk_version.as_deref().unwrap().starts_with("30."));
        assert!(!m.cost_types.is_empty());

        let back = Measurement::read(&dir.join("counter_bump.json")).unwrap();
        assert_eq!(back, m);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Documents the observed relation between the two SDK sources: the
    /// budget breakdown meters at least as much CPU as the invocation estimate.
    #[test]
    fn cost_types_cover_at_least_the_invocation() {
        let m = measure(&bumped(), "a");
        let budget_cpu: u64 = m.cost_types.iter().map(|c| c.cpu_insns).sum();
        assert!(budget_cpu >= m.cpu_insns, "{budget_cpu} < {}", m.cpu_insns);
    }

    #[test]
    fn measurements_are_deterministic() {
        assert_eq!(measure(&bumped(), "a"), measure(&bumped(), "a"));
    }

    #[test]
    #[should_panic(expected = "invalid scenario name")]
    fn rejects_names_that_are_not_file_names() {
        measure(&bumped(), "../escape");
    }

    #[test]
    fn picks_the_matching_sdk_from_a_lock_file() {
        let lock = "[[package]]\nname = \"soroban-sdk\"\nversion = \"22.0.1\"\n\n\
                    [[package]]\nname = \"soroban-sdk\"\nversion = \"30.0.0\"\n";
        assert_eq!(
            version_in_lock(lock, "soroban-sdk", "30.").as_deref(),
            Some("30.0.0")
        );
        assert_eq!(version_in_lock(lock, "soroban-sdk", "31."), None);
    }

    #[test]
    fn scenario_guard_records_on_normal_drop() {
        let dir = std::env::temp_dir().join(format!("burnrate-guard-ok-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        {
            let env = Env::default();
            let _guard = scenario_to(&env, "guard_bump", &dir);
            let id = env.register(Counter, ());
            CounterClient::new(&env, &id).bump();
        }
        let path = dir.join("guard_bump.json");
        assert!(path.is_file(), "expected guard to write {}", path.display());
        let m = Measurement::read(&path).unwrap();
        assert_eq!(m.scenario, "guard_bump");
        assert!(m.cpu_insns > 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn scenario_guard_skips_recording_when_panicking() {
        let dir = std::env::temp_dir().join(format!("burnrate-guard-panic-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let env = Env::default();
            let _guard = scenario_to(&env, "guard_panicked", &dir);
            let id = env.register(Counter, ());
            CounterClient::new(&env, &id).bump();
            panic!("simulated test failure");
        }));
        assert!(res.is_err());
        assert!(
            !dir.join("guard_panicked.json").exists(),
            "guard must not write a measurement while unwinding"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
