//! Core logic of Burnrate: the result model, baseline files, threshold
//! grammar, comparison and report rendering.
//!
//! This crate has no Soroban dependency, so it is cheap to build and can be
//! reused by other tools that read Burnrate result files.

pub mod baseline;
pub mod compare;
pub mod metric;
pub mod model;
pub mod render;
pub mod simulate;
pub mod threshold;

pub use baseline::{Baseline, Metadata, SCHEMA_VERSION};
pub use compare::{compare, Comparison, MetricDiff, ScenarioDiff, Status};
pub use metric::Metric;
pub use model::{CostType, Measurement};
pub use threshold::{Limit, Threshold, Thresholds};

/// Errors produced by this crate.
#[derive(Debug)]
pub enum Error {
    /// A file could not be read or written.
    Io(String, std::io::Error),
    /// A file did not contain valid JSON of the expected shape.
    Json(String, serde_json::Error),
    /// A threshold expression could not be parsed.
    Threshold(String),
    /// No measurement files were found where expected.
    NoResults(String),
    /// Two measurement files describe the same scenario.
    DuplicateScenario(String),
    /// A measurement file has a scenario name outside the allowed characters.
    InvalidScenario(String),
    /// The baseline file was written with an unsupported schema.
    Schema(u32),
    /// A requested output format is not supported.
    Format(String),
    /// Stellar RPC simulation failed or was refused.
    Simulate(String),
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Error::Io(path, e) => write!(f, "{path}: {e}"),
            Error::Json(path, e) => write!(f, "{path}: invalid JSON: {e}"),
            Error::Threshold(msg) => write!(f, "invalid threshold: {msg}"),
            Error::NoResults(dir) => write!(
                f,
                "no measurement files (*.json) found in {dir}; run your tests with burnrate::record first"
            ),
            Error::DuplicateScenario(s) => {
                write!(f, "scenario '{s}' appears in more than one measurement file")
            }
            Error::InvalidScenario(path) => write!(
                f,
                "{path}: invalid scenario name (use 1-100 of A-Z a-z 0-9 - _ .)"
            ),
            Error::Schema(v) => write!(
                f,
                "unsupported baseline schema_version {v} (this burnrate reads {SCHEMA_VERSION})"
            ),
            Error::Format(s) => write!(f, "unknown format '{s}' (expected table, json or md)"),
            Error::Simulate(msg) => write!(f, "simulation error: {msg}"),
        }
    }
}

impl std::error::Error for Error {}

/// Convenience result alias.
pub type Result<T> = std::result::Result<T, Error>;
