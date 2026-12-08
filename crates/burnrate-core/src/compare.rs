//! Diff current measurements against a baseline and apply thresholds.

use serde::Serialize;

use crate::baseline::{Baseline, Metadata};
use crate::metric::Metric;
use crate::model::Measurement;
use crate::threshold::{Limit, Thresholds};

/// Outcome for a scenario.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    /// Within thresholds.
    Ok,
    /// At least one metric exceeded its threshold.
    Regressed,
    /// Present now but not in the baseline.
    New,
    /// In the baseline but not measured now.
    Removed,
}

/// Difference of one metric for one scenario.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MetricDiff {
    pub metric: Metric,
    pub baseline: i128,
    pub current: i128,
    pub delta: i128,
    /// Relative change in percent; `None` when the baseline is zero.
    pub percent: Option<f64>,
    /// The limit that applied, rendered like `+5%`.
    pub limit: Option<String>,
    pub exceeded: bool,
}

/// Differences for a scenario.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScenarioDiff {
    pub scenario: String,
    pub status: Status,
    pub metrics: Vec<MetricDiff>,
}

/// The full comparison.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Comparison {
    pub scenarios: Vec<ScenarioDiff>,
    pub warnings: Vec<String>,
}

impl Comparison {
    /// True when any scenario regressed.
    pub fn has_regressions(&self) -> bool {
        self.scenarios.iter().any(|s| s.status == Status::Regressed)
    }

    /// True when any baseline scenario was not measured.
    pub fn has_removed(&self) -> bool {
        self.scenarios.iter().any(|s| s.status == Status::Removed)
    }
}

/// Whether going from `baseline` to `current` exceeds `limit`.
pub fn exceeds(baseline: i128, current: i128, limit: Limit) -> bool {
    let delta = current - baseline;
    if delta <= 0 {
        return false;
    }
    match limit {
        Limit::Absolute(max) => delta > max,
        Limit::Percent(p) => {
            if baseline == 0 {
                // Any growth from zero is an infinite relative increase.
                true
            } else {
                (delta as f64) * 100.0 > (baseline as f64) * p
            }
        }
    }
}

/// Compares `current` measurements against `baseline` using `thresholds`.
pub fn compare(
    baseline: &Baseline,
    current: &[Measurement],
    thresholds: &Thresholds,
) -> Comparison {
    let mut warnings = baseline
        .metadata
        .mismatches(&Metadata::from_measurements(current));
    let mut scenarios = Vec::new();

    for cur in current {
        match baseline
            .measurements
            .iter()
            .find(|b| b.scenario == cur.scenario)
        {
            None => scenarios.push(ScenarioDiff {
                scenario: cur.scenario.clone(),
                status: Status::New,
                metrics: Vec::new(),
            }),
            Some(base) => {
                if let (Some(a), Some(b)) = (base.wasm, cur.wasm) {
                    if a != b {
                        let mode = |w| if w { "Wasm" } else { "native" };
                        warnings.push(format!(
                            "scenario '{}' ran as {} in the baseline and {} now; numbers are not comparable",
                            cur.scenario,
                            mode(a),
                            mode(b)
                        ));
                    }
                }
                let mut metrics = Vec::new();
                for metric in Metric::ALL {
                    let (Some(b), Some(c)) = (metric.value(base), metric.value(cur)) else {
                        if thresholds.names_for_scenario(&cur.scenario, metric) {
                            warnings.push(format!(
                                "scenario '{}': '{}' has a threshold but no value to compare",
                                cur.scenario,
                                metric.name()
                            ));
                        }
                        continue;
                    };
                    let limit = thresholds.limit_for_scenario(&cur.scenario, metric);
                    let exceeded = limit.is_some_and(|l| exceeds(b, c, l));
                    metrics.push(MetricDiff {
                        metric,
                        baseline: b,
                        current: c,
                        delta: c - b,
                        percent: (b != 0).then(|| (c - b) as f64 * 100.0 / b as f64),
                        limit: limit.map(|l| l.to_string()),
                        exceeded,
                    });
                }
                let status = if metrics.iter().any(|m| m.exceeded) {
                    Status::Regressed
                } else {
                    Status::Ok
                };
                scenarios.push(ScenarioDiff {
                    scenario: cur.scenario.clone(),
                    status,
                    metrics,
                });
            }
        }
    }
    for base in &baseline.measurements {
        if !current.iter().any(|c| c.scenario == base.scenario) {
            scenarios.push(ScenarioDiff {
                scenario: base.scenario.clone(),
                status: Status::Removed,
                metrics: Vec::new(),
            });
            warnings.push(format!(
                "scenario '{}' is in the baseline but was not measured",
                base.scenario
            ));
        }
    }
    scenarios.sort_by(|a, b| a.scenario.cmp(&b.scenario));
    Comparison {
        scenarios,
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(name: &str, cpu: u64, write_bytes: u32) -> Measurement {
        Measurement {
            scenario: name.into(),
            cpu_insns: cpu,
            mem_bytes: 1000,
            read_entries: 1,
            write_entries: 1,
            read_bytes: 100,
            write_bytes,
            events_bytes: 0,
            tx_size: None,
            resource_fee: None,
            rent_fee: None,
            wasm: None,
            sdk_version: None,
            protocol: None,
            cost_types: Vec::new(),
        }
    }

    #[test]
    fn percent_boundaries() {
        assert!(!exceeds(1000, 1050, Limit::Percent(5.0)));
        assert!(exceeds(1000, 1051, Limit::Percent(5.0)));
        assert!(!exceeds(1000, 900, Limit::Percent(0.0)));
        assert!(!exceeds(1000, 1000, Limit::Percent(0.0)));
    }

    /// The table in docs/reference/thresholds.md.
    #[test]
    fn documented_examples() {
        assert!(!exceeds(1_000_000, 1_049_999, Limit::Percent(5.0)));
        assert!(exceeds(1_000_000, 1_050_001, Limit::Percent(5.0)));
        assert!(!exceeds(300, 300, Limit::Absolute(0)));
        assert!(exceeds(300, 301, Limit::Absolute(0)));
        assert!(exceeds(0, 8, Limit::Percent(50.0)));
        assert!(!exceeds(80_000, 60_000, Limit::Percent(10.0)));
    }

    #[test]
    fn absolute_boundaries() {
        assert!(!exceeds(100, 100, Limit::Absolute(0)));
        assert!(exceeds(100, 101, Limit::Absolute(0)));
        assert!(!exceeds(100, 110, Limit::Absolute(10)));
        assert!(exceeds(100, 111, Limit::Absolute(10)));
    }

    #[test]
    fn zero_baseline() {
        assert!(!exceeds(0, 0, Limit::Percent(5.0)));
        assert!(exceeds(0, 1, Limit::Percent(5.0)));
        assert!(!exceeds(0, 1, Limit::Absolute(1)));
        assert!(exceeds(0, 2, Limit::Absolute(1)));
    }

    #[test]
    fn detects_regression_and_membership_changes() {
        let base = Baseline::new(vec![m("a", 1000, 100), m("gone", 1, 1)]);
        let cur = vec![m("a", 1100, 100), m("fresh", 5, 5)];
        let t = Thresholds::parse("cpu:+5%,write_bytes:+0").unwrap();
        let c = compare(&base, &cur, &t);
        assert!(c.has_regressions());
        assert!(c.has_removed());
        let a = c.scenarios.iter().find(|s| s.scenario == "a").unwrap();
        assert_eq!(a.status, Status::Regressed);
        let cpu = a.metrics.iter().find(|d| d.metric == Metric::Cpu).unwrap();
        assert!(cpu.exceeded);
        assert_eq!(cpu.delta, 100);
        assert_eq!(cpu.percent, Some(10.0));
        let wb = a
            .metrics
            .iter()
            .find(|d| d.metric == Metric::WriteBytes)
            .unwrap();
        assert!(!wb.exceeded);
        assert_eq!(
            c.scenarios
                .iter()
                .find(|s| s.scenario == "fresh")
                .unwrap()
                .status,
            Status::New
        );
    }

    #[test]
    fn improvements_pass_and_unset_limits_never_fail() {
        let base = Baseline::new(vec![m("a", 1000, 100)]);
        let better = compare(
            &base,
            &[m("a", 500, 50)],
            &Thresholds::parse("cpu:+0").unwrap(),
        );
        assert!(!better.has_regressions());
        let worse_unchecked = compare(
            &base,
            &[m("a", 9999, 100)],
            &Thresholds::parse("mem:+0").unwrap(),
        );
        assert!(!worse_unchecked.has_regressions());
    }

    #[test]
    fn warns_on_sdk_mismatch() {
        let mut a = m("a", 1, 1);
        a.sdk_version = Some("30.0.0".into());
        let base = Baseline::new(vec![a.clone()]);
        a.sdk_version = Some("31.0.0".into());
        let c = compare(&base, &[a], &Thresholds::default());
        assert_eq!(c.warnings.len(), 1);
    }

    #[test]
    fn applies_per_scenario_threshold_override() {
        let base = Baseline::new(vec![m("cheap", 1000, 100), m("batch", 1000, 100)]);
        // Both grow by +4%: cheap has a +2% override (fails), batch uses global +5% (passes).
        let cur = vec![m("cheap", 1040, 100), m("batch", 1040, 100)];
        let t = Thresholds::parse("cpu:+5%,cheap/cpu:+2%").unwrap();
        let c = compare(&base, &cur, &t);
        assert_eq!(
            c.scenarios
                .iter()
                .find(|s| s.scenario == "cheap")
                .unwrap()
                .status,
            Status::Regressed
        );
        assert_eq!(
            c.scenarios
                .iter()
                .find(|s| s.scenario == "batch")
                .unwrap()
                .status,
            Status::Ok
        );
    }

    #[test]
    fn warns_when_wasm_mode_changes_or_a_limited_metric_is_missing() {
        let mut a = m("a", 1, 1);
        a.wasm = Some(false);
        let base = Baseline::new(vec![a.clone()]);
        a.wasm = Some(true);
        let c = compare(&base, &[a], &Thresholds::parse("tx_size:+0").unwrap());
        assert_eq!(c.warnings.len(), 2, "{:?}", c.warnings);
    }
}
