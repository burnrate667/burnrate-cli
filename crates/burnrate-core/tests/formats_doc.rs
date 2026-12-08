//! Verifies that the JSON examples and JSON Schemas in `docs/reference/formats.md`
//! stay in sync with `burnrate-core`'s `Measurement`, `Baseline`, and `Comparison` types.

use burnrate_core::baseline::{Baseline, SCHEMA_VERSION};
use burnrate_core::compare::{Comparison, Status};
use burnrate_core::model::{is_valid_scenario, Measurement};
use std::path::Path;

fn extract_json_blocks(markdown: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut in_json = false;
    let mut buf = String::new();
    for line in markdown.lines() {
        if !in_json && line.trim() == "```json" {
            in_json = true;
            buf.clear();
        } else if in_json && line.trim() == "```" {
            in_json = false;
            blocks.push(buf.clone());
        } else if in_json {
            buf.push_str(line);
            buf.push('\n');
        }
    }
    blocks
}

#[test]
fn documented_json_examples_and_schemas_match_core_types() {
    let doc_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/reference/formats.md");
    let markdown = std::fs::read_to_string(&doc_path)
        .unwrap_or_else(|e| panic!("failed to read {}: {e}", doc_path.display()));
    let blocks = extract_json_blocks(&markdown);
    assert_eq!(
        blocks.len(),
        6,
        "expected 3 format examples + 3 JSON Schemas in docs/reference/formats.md"
    );

    // 1. Measurement example
    let measurement: Measurement =
        serde_json::from_str(&blocks[0]).expect("measurement example must deserialize");
    assert!(is_valid_scenario(&measurement.scenario));
    assert!(!measurement.cost_types.is_empty());

    // 2. Baseline example
    let baseline: Baseline =
        serde_json::from_str(&blocks[1]).expect("baseline example must deserialize");
    assert_eq!(baseline.schema_version, SCHEMA_VERSION);
    assert!(!baseline.measurements.is_empty());

    // 3. Comparison example
    let comparison: Comparison =
        serde_json::from_str(&blocks[2]).expect("comparison example must deserialize");
    assert_eq!(comparison.scenarios.len(), 1);
    assert_eq!(comparison.scenarios[0].status, Status::Regressed);

    // 4-6. JSON Schemas parse as valid JSON objects with $schema and title
    for (idx, expected_title) in [
        (3, "BurnrateMeasurement"),
        (4, "BurnrateBaseline"),
        (5, "BurnrateComparison"),
    ] {
        let schema: serde_json::Value =
            serde_json::from_str(&blocks[idx]).expect("schema block must be valid JSON");
        assert_eq!(
            schema.get("$schema").and_then(|v| v.as_str()),
            Some("https://json-schema.org/draft/2020-12/schema")
        );
        assert_eq!(
            schema.get("title").and_then(|v| v.as_str()),
            Some(expected_title)
        );
    }
}
