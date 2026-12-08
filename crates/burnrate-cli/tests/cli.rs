//! End to end: record a real Soroban invocation, store a baseline with the
//! `burnrate` binary, change the contract and check that the gate fails.

use soroban_sdk::{contract, contractimpl, Env};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

mod before {
    use soroban_sdk::{contract, contractimpl, Env};

    #[contract]
    pub struct Writer;

    #[contractimpl]
    impl Writer {
        pub fn run(env: Env) {
            env.storage().persistent().set(&1u32, &1u32);
        }
    }
}

/// The "regression": five writes where one used to be enough.
#[contract]
struct After;

#[contractimpl]
impl After {
    pub fn run(env: Env) {
        for key in 1u32..=5 {
            env.storage().persistent().set(&key, &key);
        }
    }
}

fn record_before(scenario: &str, dir: &Path) {
    let env = Env::default();
    before::WriterClient::new(&env, &env.register(before::Writer, ())).run();
    burnrate::record_to(&env, scenario, dir);
}

fn record_after(scenario: &str, dir: &Path) {
    let env = Env::default();
    AfterClient::new(&env, &env.register(After, ())).run();
    burnrate::record_to(&env, scenario, dir);
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("burnrate-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn burnrate_cmd(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_burnrate"))
        .current_dir(dir)
        .env_remove("BURNRATE_DIR")
        .env_remove("CARGO_TARGET_DIR")
        .args(args)
        .output()
        .expect("run burnrate")
}

fn code(dir: &Path, args: &[&str]) -> Option<i32> {
    burnrate_cmd(dir, args).status.code()
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn baseline_compare_and_regression() {
    let dir = scratch("regression");
    let measurements = dir.join("target").join("burnrate");

    record_before("run", &measurements);
    let o = burnrate_cmd(&dir, &["baseline"]);
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    assert!(dir.join(".burnrate/baseline.json").is_file());

    // Unchanged code passes, even with no tolerance at all.
    record_before("run", &measurements);
    let o = burnrate_cmd(&dir, &["compare", "--threshold", "*:+0"]);
    assert_eq!(o.status.code(), Some(0), "{}", stdout(&o));

    // The changed contract fails the gate.
    record_after("run", &measurements);
    let o = burnrate_cmd(&dir, &["compare", "--format", "md"]);
    assert_eq!(o.status.code(), Some(1), "{}", stdout(&o));
    let text = stdout(&o);
    assert!(text.contains("1 scenario(s) exceeded"), "{text}");
    assert!(text.contains("cpu:"), "{text}");
    assert!(text.contains("fee:"), "{text}");

    let o = burnrate_cmd(&dir, &["compare", "--format", "json"]);
    assert!(stdout(&o).contains("\"regressed\""));
}

#[test]
fn missing_scenarios_and_errors_have_distinct_exit_codes() {
    let dir = scratch("errors");
    let measurements = dir.join("m");
    let m = measurements.to_str().unwrap();

    // Nothing recorded yet: a usage error, not a regression.
    assert_eq!(code(&dir, &["report", "--from", m]), Some(2));

    record_before("run", &measurements);
    std::fs::copy(
        measurements.join("run.json"),
        measurements.join("copy.json"),
    )
    .unwrap();
    assert_eq!(code(&dir, &["baseline", "--from", m]), Some(2), "duplicate");
    std::fs::remove_file(measurements.join("copy.json")).unwrap();
    assert_eq!(code(&dir, &["baseline", "--from", m]), Some(0));

    let other = dir.join("other");
    record_before("renamed", &other);
    let o = other.to_str().unwrap();
    assert_eq!(code(&dir, &["compare", "--from", o]), Some(0));
    assert_eq!(
        code(&dir, &["compare", "--from", o, "--fail-on-missing"]),
        Some(1)
    );
    assert_eq!(
        code(&dir, &["compare", "--from", o, "--threshold", "nope:+1"]),
        Some(2)
    );
}

#[test]
fn report_lists_cost_types() {
    let dir = scratch("report");
    record_before("run", &dir.join("target").join("burnrate"));
    let o = burnrate_cmd(&dir, &["report"]);
    assert!(o.status.success());
    let text = stdout(&o);
    assert!(text.contains("Largest host cost types"), "{text}");
}

#[test]
fn baseline_commit_flag_and_env_show_in_compare() {
    let dir = scratch("commit");
    let measurements = dir.join("target").join("burnrate");
    record_before("run", &measurements);

    let o = burnrate_cmd(&dir, &["baseline", "--commit", "abc1234def5678"]);
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    let raw = std::fs::read_to_string(dir.join(".burnrate/baseline.json")).unwrap();
    assert!(raw.contains("\"commit\": \"abc1234def5678\""), "{raw}");

    let table = stdout(&burnrate_cmd(&dir, &["compare", "--format", "table"]));
    assert!(table.contains("Baseline commit: abc1234def5678"), "{table}");

    let md = stdout(&burnrate_cmd(&dir, &["compare", "--format", "md"]));
    assert!(md.contains("Baseline commit: `abc1234def5678`"), "{md}");

    // Also picks up GITHUB_SHA when --commit is omitted.
    let o = Command::new(env!("CARGO_BIN_EXE_burnrate"))
        .current_dir(&dir)
        .env_remove("BURNRATE_DIR")
        .env_remove("CARGO_TARGET_DIR")
        .env("GITHUB_SHA", "9999aaaa0000bbbb")
        .args(["baseline"])
        .output()
        .expect("run burnrate with GITHUB_SHA");
    assert_eq!(o.status.code(), Some(0), "{o:?}");
    let raw = std::fs::read_to_string(dir.join(".burnrate/baseline.json")).unwrap();
    assert!(raw.contains("\"commit\": \"9999aaaa0000bbbb\""), "{raw}");
}
