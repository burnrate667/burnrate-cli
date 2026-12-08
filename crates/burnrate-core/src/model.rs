//! The result model written by the helper crate and read by the CLI.

use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::{Error, Result};

/// Resources used by one named scenario.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Measurement {
    pub scenario: String,
    pub cpu_insns: u64,
    pub mem_bytes: u64,
    pub read_entries: u32,
    pub write_entries: u32,
    pub read_bytes: u32,
    pub write_bytes: u32,
    pub events_bytes: u32,
    /// Transaction size in bytes, when known (simulation mode).
    #[serde(default)]
    pub tx_size: Option<u32>,
    /// Estimated resource fee in stroops, excluding rent, when computable.
    #[serde(default)]
    pub resource_fee: Option<i64>,
    /// Estimated storage rent fee in stroops, when computable.
    #[serde(default)]
    pub rent_fee: Option<i64>,
    /// `true` when a Wasm VM executed during the invocation, `false` when the
    /// contract ran natively (which omits VM costs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wasm: Option<bool>,
    /// `soroban-sdk` version that produced the numbers, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sdk_version: Option<String>,
    /// Protocol version of the test environment, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<u32>,
    /// Metered cost types of the invocation, most CPU first. Used by
    /// `burnrate report`; not stored in baselines.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cost_types: Vec<CostType>,
}

/// CPU and memory attributed to one host cost type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CostType {
    pub name: String,
    pub cpu_insns: u64,
    pub mem_bytes: u64,
}

impl Measurement {
    /// Reads one measurement file.
    pub fn read(path: &Path) -> Result<Measurement> {
        let p = path.display().to_string();
        let text = std::fs::read_to_string(path).map_err(|e| Error::Io(p.clone(), e))?;
        serde_json::from_str(&text).map_err(|e| Error::Json(p, e))
    }
}

/// Reads every `*.json` measurement file in `dir`, sorted by scenario name.
pub fn read_dir(dir: &Path) -> Result<Vec<Measurement>> {
    let d = dir.display().to_string();
    let entries = std::fs::read_dir(dir).map_err(|e| Error::Io(d.clone(), e))?;
    let mut out = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| Error::Io(d.clone(), e))?.path();
        if path.extension().is_some_and(|e| e == "json") {
            let m = Measurement::read(&path)?;
            // Files are untrusted (they may come from a pull request) and names
            // end up in PR comments, so apply the same rule as when recording.
            if !is_valid_scenario(&m.scenario) {
                return Err(Error::InvalidScenario(path.display().to_string()));
            }
            out.push(m);
        }
    }
    if out.is_empty() {
        return Err(Error::NoResults(d));
    }
    out.sort_by(|a, b| a.scenario.cmp(&b.scenario));
    if let Some(w) = out.windows(2).find(|w| w[0].scenario == w[1].scenario) {
        return Err(Error::DuplicateScenario(w[0].scenario.clone()));
    }
    Ok(out)
}

/// Whether `scenario` is a valid name: 1 to 100 ASCII letters, digits, `-`,
/// `_` or `.`. The name doubles as the file name of the measurement and is
/// printed into pull request comments, so nothing else is accepted.
pub fn is_valid_scenario(scenario: &str) -> bool {
    !scenario.is_empty()
        && scenario.len() <= 100
        && scenario
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, file: &str, scenario: &str) {
        let json = format!(
            r#"{{"scenario":{scenario:?},"cpu_insns":1,"mem_bytes":1,"read_entries":1,
               "write_entries":1,"read_bytes":0,"write_bytes":1,"events_bytes":0}}"#
        );
        std::fs::write(dir.join(file), json).unwrap();
    }

    fn temp(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("burnrate-model-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn reads_valid_files_sorted() {
        let dir = temp("ok");
        write(&dir, "b.json", "b");
        write(&dir, "a.json", "a");
        std::fs::write(dir.join("notes.txt"), "ignored").unwrap();
        let names: Vec<_> = read_dir(&dir)
            .unwrap()
            .into_iter()
            .map(|m| m.scenario)
            .collect();
        assert_eq!(names, ["a", "b"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_scenario_names_that_were_not_recorded_by_burnrate() {
        let dir = temp("bad");
        write(&dir, "x.json", "[click](https://example.com)");
        assert!(matches!(read_dir(&dir), Err(Error::InvalidScenario(_))));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
