//! Snapshot tests for the Markdown output posted to pull requests.
//!
//! Set `UPDATE_SNAPSHOTS=1` to rewrite the files after an intended change.

use burnrate_core::render::{self, Format};
use burnrate_core::{compare, Baseline, CostType, Measurement, Thresholds};

fn measurement(scenario: &str, cpu: u64, write_bytes: u32, fee: i64) -> Measurement {
    Measurement {
        scenario: scenario.into(),
        cpu_insns: cpu,
        mem_bytes: 20_000,
        read_entries: 3,
        write_entries: 2,
        read_bytes: 0,
        write_bytes,
        events_bytes: 0,
        tx_size: None,
        resource_fee: Some(fee),
        rent_fee: Some(40),
        wasm: Some(false),
        sdk_version: Some("30.0.0".into()),
        protocol: Some(28),
        cost_types: vec![
            CostType {
                name: "MemCpy".into(),
                cpu_insns: 1_500,
                mem_bytes: 0,
            },
            CostType {
                name: "MemAlloc".into(),
                cpu_insns: 900,
                mem_bytes: 64,
            },
        ],
    }
}

fn check(name: &str, actual: &str) {
    let snapshots = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/snapshots");
    let path = snapshots.join(name);
    if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
        std::fs::create_dir_all(&snapshots).unwrap();
        std::fs::write(&path, actual).unwrap();
    }
    let expected = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("could not read {}: {error}", path.display()));
    assert_eq!(actual, expected, "snapshot {name} changed");
}

#[test]
fn comparison_markdown() {
    let base = Baseline::new(vec![
        measurement("mint", 100_000, 200, 5_000),
        measurement("transfer", 200_000, 300, 8_000),
    ]);
    let current = [
        measurement("mint", 100_500, 200, 5_000),
        measurement("transfer", 260_000, 420, 9_500),
    ];
    let thresholds = Thresholds::parse("cpu:+5%,fee:+10%,write_bytes:+0").unwrap();
    let cmp = compare(&base, &current, &thresholds);
    check(
        "comparison.md",
        &render::comparison(&cmp, Format::Markdown).unwrap(),
    );
}

#[test]
fn report_markdown() {
    let ms = [measurement("mint", 100_000, 200, 5_000)];
    check("report.md", &render::report(&ms, Format::Markdown).unwrap());
}

#[test]
fn hostile_scenario_names_cannot_break_the_comment() {
    let ms = [measurement("a|b`<img>@someone\nc", 1, 1, 1)];
    let out = render::report(&ms, Format::Markdown).unwrap();
    assert!(!out.contains("<img>"));
    assert!(!out.contains("@someone"));
    assert!(out.contains("a_b__img__someone c"));
}
