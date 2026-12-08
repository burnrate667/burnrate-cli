//! The committed baseline file (`.burnrate/baseline.json`).

use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::model::Measurement;
use crate::{Error, Result};

/// Current baseline file schema version.
pub const SCHEMA_VERSION: u32 = 1;

/// Context about how the numbers were produced. Different SDK versions or
/// protocols give different numbers, so comparisons warn on mismatch.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Metadata {
    #[serde(default)]
    pub sdk_version: Option<String>,
    #[serde(default)]
    pub protocol: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
}

impl Metadata {
    /// Derives metadata from measurements (first value found wins).
    pub fn from_measurements(ms: &[Measurement]) -> Metadata {
        Metadata {
            sdk_version: ms.iter().find_map(|m| m.sdk_version.clone()),
            protocol: ms.iter().find_map(|m| m.protocol),
            commit: None,
        }
    }

    /// Human-readable warnings for differences between `self` (baseline) and `current`.
    pub fn mismatches(&self, current: &Metadata) -> Vec<String> {
        let mut w = Vec::new();
        if let (Some(a), Some(b)) = (&self.sdk_version, &current.sdk_version) {
            if a != b {
                w.push(format!(
                    "soroban-sdk version differs (baseline {a}, current {b}); numbers may not be comparable"
                ));
            }
        }
        if let (Some(a), Some(b)) = (self.protocol, current.protocol) {
            if a != b {
                w.push(format!(
                    "protocol version differs (baseline {a}, current {b}); numbers may not be comparable"
                ));
            }
        }
        w
    }
}

/// The baseline file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Baseline {
    pub schema_version: u32,
    #[serde(default)]
    pub metadata: Metadata,
    pub measurements: Vec<Measurement>,
}

impl Baseline {
    /// Builds a baseline from measurements, sorted by scenario for stable diffs.
    pub fn new(mut measurements: Vec<Measurement>) -> Baseline {
        measurements.sort_by(|a, b| a.scenario.cmp(&b.scenario));
        // Cost type detail is for reports; keeping it out keeps diffs reviewable.
        for m in &mut measurements {
            m.cost_types.clear();
        }
        Baseline {
            schema_version: SCHEMA_VERSION,
            metadata: Metadata::from_measurements(&measurements),
            measurements,
        }
    }

    /// Attaches a commit SHA to the baseline metadata (empty strings are ignored).
    pub fn with_commit(mut self, commit: impl Into<String>) -> Baseline {
        let sha = commit.into();
        let trimmed = sha.trim();
        self.metadata.commit = (!trimmed.is_empty()).then(|| trimmed.to_string());
        self
    }

    /// Writes the baseline as pretty JSON, creating parent directories.
    pub fn write(&self, path: &Path) -> Result<()> {
        let p = path.display().to_string();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|e| Error::Io(p.clone(), e))?;
            }
        }
        let mut text = serde_json::to_string_pretty(self).map_err(|e| Error::Json(p.clone(), e))?;
        text.push('\n');
        std::fs::write(path, text).map_err(|e| Error::Io(p, e))
    }

    /// Reads a baseline file.
    pub fn read(path: &Path) -> Result<Baseline> {
        let p = path.display().to_string();
        let text = std::fs::read_to_string(path).map_err(|e| Error::Io(p.clone(), e))?;
        let baseline: Baseline = serde_json::from_str(&text).map_err(|e| Error::Json(p, e))?;
        if baseline.schema_version != SCHEMA_VERSION {
            return Err(Error::Schema(baseline.schema_version));
        }
        Ok(baseline)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_legacy_baseline_without_commit_field() {
        let dir = std::env::temp_dir().join(format!("burnrate-base-legacy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("baseline.json");
        let legacy = r#"{
  "schema_version": 1,
  "metadata": {
    "sdk_version": "30.0.0",
    "protocol": 28
  },
  "measurements": []
}"#;
        std::fs::write(&path, legacy).unwrap();
        let loaded = Baseline::read(&path).unwrap();
        assert_eq!(loaded.schema_version, SCHEMA_VERSION);
        assert_eq!(loaded.metadata.sdk_version.as_deref(), Some("30.0.0"));
        assert_eq!(loaded.metadata.protocol, Some(28));
        assert_eq!(loaded.metadata.commit, None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn roundtrips_baseline_with_commit_metadata() {
        let dir = std::env::temp_dir().join(format!("burnrate-base-commit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("baseline.json");
        let base = Baseline::new(vec![]).with_commit("0123456789abcdef");
        base.write(&path).unwrap();
        let raw = std::fs::read_to_string(&path).unwrap();
        assert!(raw.contains(r#""commit": "0123456789abcdef""#), "{raw}");
        let loaded = Baseline::read(&path).unwrap();
        assert_eq!(loaded.metadata.commit.as_deref(), Some("0123456789abcdef"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
