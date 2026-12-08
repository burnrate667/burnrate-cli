//! Snapshot and security tests for SVG cost breakdown charts.
//!
//! Set `UPDATE_SNAPSHOTS=1` to rewrite snapshot files after an intended change.

use burnrate_core::render;
use burnrate_core::{CostType, Measurement};

fn sample_measurement(scenario: &str) -> Measurement {
    Measurement {
        scenario: scenario.into(),
        cpu_insns: 100_000,
        mem_bytes: 20_000,
        read_entries: 3,
        write_entries: 2,
        read_bytes: 0,
        write_bytes: 200,
        events_bytes: 0,
        tx_size: None,
        resource_fee: Some(5_000),
        rent_fee: Some(40),
        wasm: Some(false),
        sdk_version: Some("30.0.0".into()),
        protocol: Some(28),
        cost_types: vec![
            CostType {
                name: "WasmInsnExec".into(),
                cpu_insns: 62_400,
                mem_bytes: 0,
            },
            CostType {
                name: "MemCpy".into(),
                cpu_insns: 18_200,
                mem_bytes: 0,
            },
            CostType {
                name: "MemAlloc".into(),
                cpu_insns: 9_400,
                mem_bytes: 4_096,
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
fn svg_snapshot_and_determinism() {
    let m = sample_measurement("token_transfer");
    let first = render::scenario_svg(&m);
    let second = render::scenario_svg(&m);
    assert_eq!(
        first, second,
        "SVG output must be byte-for-byte deterministic"
    );
    check("token_transfer.svg", &first);
}

#[test]
fn svg_escapes_xml_special_characters() {
    let mut m = sample_measurement(r#"bad<script>&"'"#);
    m.cost_types[0].name = r#"Cost<A>&"B"'C"#.into();
    let svg = render::scenario_svg(&m);
    assert!(!svg.contains("<script>"), "{svg}");
    assert!(svg.contains("bad&lt;script&gt;&amp;&quot;&apos;"), "{svg}");
    assert!(
        svg.contains("Cost&lt;A&gt;&amp;&quot;B&quot;&apos;C"),
        "{svg}"
    );
}

#[test]
fn svg_handles_empty_cost_types() {
    let mut m = sample_measurement("empty_costs");
    m.cost_types.clear();
    let svg = render::scenario_svg(&m);
    assert!(svg.contains("No host cost types recorded"), "{svg}");
}
