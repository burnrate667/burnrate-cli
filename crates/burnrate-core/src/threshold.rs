//! Threshold grammar: `metric:+5%`, `scenario/metric:+2%`, `metric:+100`, comma separated.
//!
//! * `cpu:+5%` allows CPU to grow by at most 5 percent across all scenarios.
//! * `token_transfer/cpu:+2%` overrides the CPU limit for the `token_transfer` scenario.
//! * `token_transfer/*:+8%` sets a default for all metrics in `token_transfer`.
//! * `write_bytes:+0` allows no growth at all (absolute delta).
//! * `*:+10%` sets a default for metrics without their own entry.
//! * A leading `+` is optional; decreases never fail.
//! * Precedence: `scenario/metric` > `scenario/*` > `metric` > `*`.

use std::path::Path;

use crate::metric::Metric;
use crate::model::is_valid_scenario;
use crate::{Error, Result};

/// The allowed growth for a metric.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Limit {
    /// Maximum relative growth, in percent.
    Percent(f64),
    /// Maximum absolute growth, in the metric's unit.
    Absolute(i128),
}

impl std::fmt::Display for Limit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Limit::Percent(p) => write!(f, "+{p}%"),
            Limit::Absolute(a) => write!(f, "+{a}"),
        }
    }
}

/// One threshold: an optional scenario, a metric (or `None` for the `*` default) and its limit.
#[derive(Debug, Clone, PartialEq)]
pub struct Threshold {
    /// Scenario this rule applies to, or `None` for all scenarios.
    pub scenario: Option<String>,
    /// Metric this rule applies to, or `None` for `*`.
    pub metric: Option<Metric>,
    pub limit: Limit,
}

/// A parsed set of thresholds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Thresholds {
    pub items: Vec<Threshold>,
}

impl Thresholds {
    /// Parses a comma- or newline-separated threshold list.
    pub fn parse(s: &str) -> Result<Thresholds> {
        let mut items = Vec::new();
        for raw_line in s.lines() {
            let line = raw_line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            for part in line.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                let (lhs, value) = part.split_once(':').ok_or_else(|| {
                    Error::Threshold(format!(
                        "'{part}' must look like metric:+5% or scenario/metric:+5%"
                    ))
                })?;
                let (scenario, metric_name) = match lhs.rsplit_once('/') {
                    Some((sc, m)) => {
                        let sc = sc.trim();
                        if !is_valid_scenario(sc) {
                            return Err(Error::Threshold(format!(
                                "invalid scenario name '{sc}' in '{part}'"
                            )));
                        }
                        (Some(sc.to_string()), m.trim())
                    }
                    None => (None, lhs.trim()),
                };
                let metric = if metric_name == "*" {
                    None
                } else {
                    Some(Metric::parse(metric_name).ok_or_else(|| {
                        let known: Vec<_> = Metric::ALL.iter().map(|m| m.name()).collect();
                        Error::Threshold(format!(
                            "unknown metric '{}' (known: {}, *)",
                            metric_name,
                            known.join(", ")
                        ))
                    })?)
                };
                items.push(Threshold {
                    scenario,
                    metric,
                    limit: parse_limit(value.trim())?,
                });
            }
        }
        Ok(Thresholds { items })
    }

    /// Reads threshold rules from a file (newline or comma separated; `#` starts a comment).
    pub fn read_file(path: &Path) -> Result<Thresholds> {
        let p = path.display().to_string();
        let text = std::fs::read_to_string(path).map_err(|e| Error::Io(p, e))?;
        Self::parse(&text)
    }

    /// Appends rules from `other` so later entries take precedence at the same specificity.
    pub fn extend(&mut self, other: Thresholds) {
        self.items.extend(other.items);
    }

    /// Checks that every scenario-scoped rule refers to a known scenario name.
    pub fn validate_scenarios(&self, known: &[&str]) -> Result<()> {
        for t in &self.items {
            if let Some(sc) = &t.scenario {
                if !known.iter().any(|k| k == sc) {
                    return Err(Error::Threshold(format!(
                        "unknown scenario '{sc}' (known: {})",
                        known.join(", ")
                    )));
                }
            }
        }
        Ok(())
    }

    /// Whether `metric` has its own global entry (not only the `*` default).
    pub fn names(&self, metric: Metric) -> bool {
        self.items
            .iter()
            .any(|t| t.scenario.is_none() && t.metric == Some(metric))
    }

    /// Whether `metric` has an explicit entry for `scenario` or globally.
    pub fn names_for_scenario(&self, scenario: &str, metric: Metric) -> bool {
        self.items.iter().any(|t| {
            t.metric == Some(metric)
                && (t.scenario.is_none() || t.scenario.as_deref() == Some(scenario))
        })
    }

    /// The global limit that applies to `metric`: its own entry, else the `*` default.
    pub fn limit_for(&self, metric: Metric) -> Option<Limit> {
        self.items
            .iter()
            .rev()
            .find(|t| t.scenario.is_none() && t.metric == Some(metric))
            .or_else(|| {
                self.items
                    .iter()
                    .rev()
                    .find(|t| t.scenario.is_none() && t.metric.is_none())
            })
            .map(|t| t.limit)
    }

    /// The limit that applies to `metric` in `scenario`.
    ///
    /// Precedence (most specific wins; last entry wins on ties):
    /// 1. `scenario/metric`
    /// 2. `scenario/*`
    /// 3. `metric`
    /// 4. `*`
    pub fn limit_for_scenario(&self, scenario: &str, metric: Metric) -> Option<Limit> {
        self.items
            .iter()
            .rev()
            .find(|t| t.scenario.as_deref() == Some(scenario) && t.metric == Some(metric))
            .or_else(|| {
                self.items
                    .iter()
                    .rev()
                    .find(|t| t.scenario.as_deref() == Some(scenario) && t.metric.is_none())
            })
            .or_else(|| {
                self.items
                    .iter()
                    .rev()
                    .find(|t| t.scenario.is_none() && t.metric == Some(metric))
            })
            .or_else(|| {
                self.items
                    .iter()
                    .rev()
                    .find(|t| t.scenario.is_none() && t.metric.is_none())
            })
            .map(|t| t.limit)
    }
}

fn parse_limit(v: &str) -> Result<Limit> {
    let v = v.strip_prefix('+').unwrap_or(v);
    if let Some(p) = v.strip_suffix('%') {
        let pct: f64 = p
            .trim()
            .parse()
            .map_err(|_| Error::Threshold(format!("'{v}' is not a valid percentage")))?;
        if !pct.is_finite() || pct < 0.0 {
            return Err(Error::Threshold(format!(
                "'{v}' must be a non-negative percentage"
            )));
        }
        Ok(Limit::Percent(pct))
    } else {
        let abs: i128 = v
            .parse()
            .map_err(|_| Error::Threshold(format!("'{v}' is not a valid integer limit")))?;
        if abs < 0 {
            return Err(Error::Threshold(format!("'{v}' must be non-negative")));
        }
        Ok(Limit::Absolute(abs))
    }
}

/// Default thresholds used when none are given.
pub const DEFAULT: &str = "cpu:+5%,fee:+10%";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_percent_and_absolute() {
        let t = Thresholds::parse("cpu:+5%, write_bytes:+0,fee:10%").unwrap();
        assert_eq!(t.limit_for(Metric::Cpu), Some(Limit::Percent(5.0)));
        assert_eq!(t.limit_for(Metric::WriteBytes), Some(Limit::Absolute(0)));
        assert_eq!(t.limit_for(Metric::Fee), Some(Limit::Percent(10.0)));
        assert_eq!(t.limit_for(Metric::Mem), None);
    }

    #[test]
    fn wildcard_is_a_fallback() {
        let t = Thresholds::parse("*:+20%,cpu:+1%").unwrap();
        assert_eq!(t.limit_for(Metric::Cpu), Some(Limit::Percent(1.0)));
        assert_eq!(t.limit_for(Metric::Mem), Some(Limit::Percent(20.0)));
    }

    #[test]
    fn per_scenario_precedence() {
        let t = Thresholds::parse("*:+20%, cpu:+10%, token_transfer/*:+5%, token_transfer/cpu:+2%")
            .unwrap();
        // Most specific: scenario/metric
        assert_eq!(
            t.limit_for_scenario("token_transfer", Metric::Cpu),
            Some(Limit::Percent(2.0))
        );
        // Next: scenario/*
        assert_eq!(
            t.limit_for_scenario("token_transfer", Metric::Mem),
            Some(Limit::Percent(5.0))
        );
        // Next: global metric
        assert_eq!(
            t.limit_for_scenario("token_mint", Metric::Cpu),
            Some(Limit::Percent(10.0))
        );
        // Fallback: global *
        assert_eq!(
            t.limit_for_scenario("token_mint", Metric::Mem),
            Some(Limit::Percent(20.0))
        );
    }

    #[test]
    fn reads_threshold_file_with_comments() {
        let dir = std::env::temp_dir().join(format!("burnrate-thresh-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("thresholds.txt");
        std::fs::write(
            &path,
            "# Global defaults\ncpu:+5%, fee:+10%\n# Tighter limit for transfer\ntoken_transfer/cpu:+2%\n",
        )
        .unwrap();
        let t = Thresholds::read_file(&path).unwrap();
        assert_eq!(
            t.limit_for_scenario("token_transfer", Metric::Cpu),
            Some(Limit::Percent(2.0))
        );
        assert_eq!(
            t.limit_for_scenario("other", Metric::Cpu),
            Some(Limit::Percent(5.0))
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_unknown_scenarios_and_metrics_with_clear_errors() {
        let err = Thresholds::parse("token_transfer/bogus:+5%").unwrap_err();
        assert!(err.to_string().contains("unknown metric 'bogus'"), "{err}");

        let err = Thresholds::parse("../escape/cpu:+5%").unwrap_err();
        assert!(err.to_string().contains("invalid scenario name"), "{err}");

        let t = Thresholds::parse("ghost_scenario/cpu:+2%").unwrap();
        let err = t.validate_scenarios(&["mint", "transfer"]).unwrap_err();
        assert!(
            err.to_string()
                .contains("unknown scenario 'ghost_scenario'"),
            "{err}"
        );
        assert!(err.to_string().contains("mint, transfer"), "{err}");
    }

    #[test]
    fn rejects_bad_input() {
        assert!(Thresholds::parse("cpu").is_err());
        assert!(Thresholds::parse("bogus:+5%").is_err());
        assert!(Thresholds::parse("cpu:+x%").is_err());
        assert!(Thresholds::parse("cpu:-5%").is_err());
        assert!(Thresholds::parse("cpu:+1.5").is_err());
    }

    #[test]
    fn empty_is_ok() {
        assert!(Thresholds::parse("").unwrap().items.is_empty());
    }
}
