//! Threshold grammar: `metric:+5%`, `metric:+100`, comma separated.
//!
//! * `cpu:+5%` allows CPU to grow by at most 5 percent.
//! * `write_bytes:+0` allows no growth at all (absolute delta).
//! * `*:+10%` sets a default for metrics without their own entry.
//! * A leading `+` is optional; decreases never fail.

use crate::metric::Metric;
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

/// One threshold: a metric (or `None` for the `*` default) and its limit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Threshold {
    pub metric: Option<Metric>,
    pub limit: Limit,
}

/// A parsed set of thresholds.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Thresholds {
    pub items: Vec<Threshold>,
}

impl Thresholds {
    /// Parses a comma-separated threshold list.
    pub fn parse(s: &str) -> Result<Thresholds> {
        let mut items = Vec::new();
        for part in s.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            let (name, value) = part
                .split_once(':')
                .ok_or_else(|| Error::Threshold(format!("'{part}' must look like metric:+5%")))?;
            let metric = if name.trim() == "*" {
                None
            } else {
                Some(Metric::parse(name).ok_or_else(|| {
                    let known: Vec<_> = Metric::ALL.iter().map(|m| m.name()).collect();
                    Error::Threshold(format!(
                        "unknown metric '{}' (known: {}, *)",
                        name.trim(),
                        known.join(", ")
                    ))
                })?)
            };
            items.push(Threshold {
                metric,
                limit: parse_limit(value.trim())?,
            });
        }
        Ok(Thresholds { items })
    }

    /// Whether `metric` has its own entry (not only the `*` default).
    pub fn names(&self, metric: Metric) -> bool {
        self.items.iter().any(|t| t.metric == Some(metric))
    }

    /// The limit that applies to `metric`: its own entry, else the `*` default.
    pub fn limit_for(&self, metric: Metric) -> Option<Limit> {
        self.items
            .iter()
            .rev()
            .find(|t| t.metric == Some(metric))
            .or_else(|| self.items.iter().rev().find(|t| t.metric.is_none()))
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
