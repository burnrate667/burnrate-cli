//! Rendering of measurements and comparisons as table, JSON or Markdown.

use crate::compare::{Comparison, MetricDiff, ScenarioDiff, Status};
use crate::metric::Metric;
use crate::model::Measurement;
use std::path::{Path, PathBuf};

use crate::{Error, Result};

/// Output format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Table,
    Json,
    Markdown,
    Svg,
}

impl Format {
    /// Parses `table`, `json`, `md` or `markdown`.
    pub fn parse(s: &str) -> Result<Format> {
        match s.to_ascii_lowercase().as_str() {
            "table" => Ok(Format::Table),
            "json" => Ok(Format::Json),
            "md" | "markdown" => Ok(Format::Markdown),
            "svg" => Ok(Format::Svg),
            _ => Err(Error::Format(s.to_string())),
        }
    }
}

fn thousands(v: i128) -> String {
    let s = v.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if v < 0 {
        format!("-{out}")
    } else {
        out
    }
}

fn pct(d: &MetricDiff) -> String {
    match d.percent {
        Some(p) => format!("{p:+.1}%"),
        None if d.delta == 0 => "0.0%".into(),
        None => "new".into(),
    }
}

fn delta(d: &MetricDiff) -> String {
    if d.delta > 0 {
        format!("+{}", thousands(d.delta))
    } else {
        thousands(d.delta)
    }
}

fn status_word(s: Status) -> &'static str {
    match s {
        Status::Ok => "ok",
        Status::Regressed => "REGRESSED",
        Status::New => "new",
        Status::Removed => "removed",
    }
}

fn pad(s: &str, w: usize, right: bool) -> String {
    if right {
        format!("{s:>w$}")
    } else {
        format!("{s:<w$}")
    }
}

fn plain_table(header: &[&str], rows: &[Vec<String>]) -> String {
    let mut widths: Vec<usize> = header.iter().map(|h| h.len()).collect();
    for r in rows {
        for (i, c) in r.iter().enumerate() {
            widths[i] = widths[i].max(c.len());
        }
    }
    let line = |cells: Vec<String>| {
        cells
            .iter()
            .enumerate()
            .map(|(i, c)| pad(c, widths[i], i != 0))
            .collect::<Vec<_>>()
            .join("  ")
            .trim_end()
            .to_string()
    };
    let mut out = vec![line(header.iter().map(|s| s.to_string()).collect())];
    out.push(
        widths
            .iter()
            .map(|w| "-".repeat(*w))
            .collect::<Vec<_>>()
            .join("  "),
    );
    for r in rows {
        out.push(line(r.clone()));
    }
    out.join("\n") + "\n"
}

fn md_table(header: &[&str], rows: &[Vec<String>]) -> String {
    let mut out = format!("| {} |\n", header.join(" | "));
    out.push_str(&format!(
        "|{}|\n",
        header
            .iter()
            .enumerate()
            .map(|(i, _)| if i == 0 { " --- " } else { " ---: " })
            .collect::<Vec<_>>()
            .join("|")
    ));
    for r in rows {
        out.push_str(&format!("| {} |\n", r.join(" | ")));
    }
    out
}

/// Makes a value safe to place in a Markdown table cell or code span. Scenario
/// names come from files, so they are not trusted.
fn clean(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '|' | '`' | '<' | '>' | '@' => '_',
            c if c.is_control() => ' ',
            c => c,
        })
        .collect()
}

/// The metrics that have a value in at least one measurement.
fn present(ms: &[Measurement]) -> Vec<Metric> {
    Metric::ALL
        .into_iter()
        .filter(|metric| ms.iter().any(|m| metric.value(m).is_some()))
        .collect()
}

fn measurement_row(m: &Measurement, metrics: &[Metric]) -> Vec<String> {
    let mut row = vec![clean(&m.scenario)];
    for metric in metrics {
        row.push(metric.value(m).map(thousands).unwrap_or_else(|| "-".into()));
    }
    row
}

/// Why cost types can add up to more than `cpu`: they come from the SDK's
/// budget, which meters all host work since the last top-level invocation
/// started (test harness work included), while `cpu` comes from the SDK's
/// per-invocation resource estimate. Observed with soroban-sdk 30.0.0.
const COST_TYPE_NOTE: &str =
    "from the test budget, which also meters test harness work, so totals can exceed cpu; compare shares";

/// How many cost types the report lists per scenario.
const TOP_COST_TYPES: usize = 5;

fn cost_type_line(m: &Measurement) -> Option<String> {
    if m.cost_types.is_empty() {
        return None;
    }
    let items: Vec<String> = m
        .cost_types
        .iter()
        .take(TOP_COST_TYPES)
        .map(|c| format!("{} {}", clean(&c.name), thousands(c.cpu_insns.into())))
        .collect();
    Some(items.join(", "))
}

/// The largest scenarios per dimension (the "expensive operations" view).
pub fn top_contributors(ms: &[Measurement], n: usize) -> Vec<(Metric, Vec<(String, i128)>)> {
    let mut out = Vec::new();
    for metric in Metric::ALL {
        let mut v: Vec<(String, i128)> = ms
            .iter()
            .filter_map(|m| metric.value(m).map(|x| (m.scenario.clone(), x)))
            .filter(|(_, x)| *x > 0)
            .collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(n);
        if !v.is_empty() {
            out.push((metric, v));
        }
    }
    out
}

/// Renders a report of measurements.
pub fn report(ms: &[Measurement], format: Format) -> Result<String> {
    let metrics = present(ms);
    let rows: Vec<Vec<String>> = ms.iter().map(|m| measurement_row(m, &metrics)).collect();
    let mut header = vec!["scenario"];
    header.extend(metrics.iter().map(|m| m.name()));
    let top = top_contributors(ms, 3);
    Ok(match format {
        Format::Json => {
            serde_json::to_string_pretty(ms).map_err(|e| Error::Json("report".into(), e))? + "\n"
        }
        Format::Table => {
            let mut out = plain_table(&header, &rows);
            out.push_str("\nMost expensive scenarios per dimension\n");
            for (metric, v) in &top {
                let items: Vec<String> = v
                    .iter()
                    .map(|(s, x)| format!("{s} ({})", thousands(*x)))
                    .collect();
                out.push_str(&format!("  {:<14}{}\n", metric.name(), items.join(", ")));
            }
            if ms.iter().any(|m| !m.cost_types.is_empty()) {
                out.push_str("\nLargest host cost types by CPU instructions\n");
                out.push_str(&format!("  ({COST_TYPE_NOTE})\n"));
                for m in ms {
                    if let Some(line) = cost_type_line(m) {
                        out.push_str(&format!("  {}: {line}\n", clean(&m.scenario)));
                    }
                }
            }
            out
        }
        Format::Markdown => {
            let mut out = String::from("### Burnrate report\n\n");
            out.push_str(&md_table(&header, &rows));
            out.push_str("\n**Most expensive scenarios per dimension**\n\n");
            for (metric, v) in &top {
                let items: Vec<String> = v
                    .iter()
                    .map(|(s, x)| format!("`{}` ({})", clean(s), thousands(*x)))
                    .collect();
                out.push_str(&format!("- `{}`: {}\n", metric.name(), items.join(", ")));
            }
            if ms.iter().any(|m| !m.cost_types.is_empty()) {
                out.push_str("\n**Largest host cost types by CPU instructions**\n\n");
                out.push_str(&format!("_{COST_TYPE_NOTE}_\n\n"));
                for m in ms {
                    if let Some(line) = cost_type_line(m) {
                        out.push_str(&format!("- `{}`: {line}\n", clean(&m.scenario)));
                    }
                }
            }
            out
        }
        Format::Svg => {
            return Err(Error::Format(
                "svg requires per-scenario output directory (--out <dir>)".into(),
            ));
        }
    })
}

/// Escapes XML special characters so untrusted scenario and cost-type names
/// cannot inject markup into SVG output.
pub fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}

/// Renders a deterministic SVG horizontal bar chart of host cost types for one scenario.
pub fn scenario_svg(m: &Measurement) -> String {
    const WIDTH: usize = 760;
    const PAD_X: usize = 24;
    const HEADER_H: usize = 68;
    const ROW_H: usize = 28;
    const LABEL_W: usize = 210;
    const BAR_MAX_W: usize = 320;
    const MAX_BARS: usize = 10;

    let mut costs = m.cost_types.clone();
    costs.sort_by(|a, b| b.cpu_insns.cmp(&a.cpu_insns).then(a.name.cmp(&b.name)));
    costs.truncate(MAX_BARS);

    let rows_count = costs.len().max(1);
    let height = HEADER_H + rows_count * ROW_H + 36;
    let total_cpu: u64 = costs.iter().map(|c| c.cpu_insns).sum();
    let max_cpu: u64 = costs.iter().map(|c| c.cpu_insns).max().unwrap_or(0);

    let title = xml_escape(&m.scenario);
    let subtitle = format!(
        "CPU: {} insns | Memory: {} B",
        thousands(m.cpu_insns.into()),
        thousands(m.mem_bytes.into())
    );

    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{WIDTH}\" height=\"{height}\" viewBox=\"0 0 {WIDTH} {height}\" role=\"img\" aria-label=\"Burnrate cost breakdown for {title}\">\n"
    ));
    out.push_str("  <style>\n");
    out.push_str("    .bg { fill: #0d1117; }\n");
    out.push_str("    .title { font: 600 16px ui-monospace, SFMono-Regular, Menlo, monospace; fill: #f0f6fc; }\n");
    out.push_str("    .sub { font: 400 12px ui-monospace, SFMono-Regular, Menlo, monospace; fill: #8b949e; }\n");
    out.push_str("    .label { font: 400 12px ui-monospace, SFMono-Regular, Menlo, monospace; fill: #c9d1d9; }\n");
    out.push_str("    .val { font: 400 11px ui-monospace, SFMono-Regular, Menlo, monospace; fill: #8b949e; }\n");
    out.push_str("    .track { fill: #21262d; }\n");
    out.push_str("    .bar { fill: #58a6ff; }\n");
    out.push_str("  </style>\n");
    out.push_str(&format!(
        "  <rect class=\"bg\" x=\"0\" y=\"0\" width=\"{WIDTH}\" height=\"{height}\" rx=\"8\"/>\n"
    ));
    out.push_str(&format!(
        "  <text class=\"title\" x=\"{PAD_X}\" y=\"30\">{title}</text>\n"
    ));
    out.push_str(&format!(
        "  <text class=\"sub\" x=\"{PAD_X}\" y=\"50\">{}</text>\n",
        xml_escape(&subtitle)
    ));

    if costs.is_empty() {
        out.push_str(&format!(
            "  <text class=\"sub\" x=\"{PAD_X}\" y=\"{}\">No host cost types recorded for this scenario.</text>\n",
            HEADER_H + 18
        ));
    } else {
        let bar_x = PAD_X + LABEL_W;
        let val_x = bar_x + BAR_MAX_W + 12;
        for (idx, c) in costs.iter().enumerate() {
            let y = HEADER_H + idx * ROW_H;
            let bar_w = if max_cpu == 0 {
                0
            } else {
                ((c.cpu_insns as u128 * BAR_MAX_W as u128) / max_cpu as u128) as usize
            };
            let share = if total_cpu == 0 {
                0.0
            } else {
                (c.cpu_insns as f64) * 100.0 / (total_cpu as f64)
            };
            let label = xml_escape(&c.name);
            let val = format!(
                "{} ({share:.1}%, {} B)",
                thousands(c.cpu_insns.into()),
                thousands(c.mem_bytes.into())
            );
            out.push_str(&format!(
                "  <text class=\"label\" x=\"{PAD_X}\" y=\"{}\">{label}</text>\n",
                y + 15
            ));
            out.push_str(&format!(
                "  <rect class=\"track\" x=\"{bar_x}\" y=\"{}\" width=\"{BAR_MAX_W}\" height=\"14\" rx=\"3\"/>\n",
                y + 4
            ));
            if bar_w > 0 {
                out.push_str(&format!(
                    "  <rect class=\"bar\" x=\"{bar_x}\" y=\"{}\" width=\"{bar_w}\" height=\"14\" rx=\"3\"/>\n",
                    y + 4
                ));
            }
            out.push_str(&format!(
                "  <text class=\"val\" x=\"{val_x}\" y=\"{}\">{}</text>\n",
                y + 15,
                xml_escape(&val)
            ));
        }
    }

    out.push_str("</svg>\n");
    out
}

/// Writes one deterministic SVG cost-breakdown chart (`<scenario>.svg`) per measurement into `out_dir`.
pub fn write_svg_reports(ms: &[Measurement], out_dir: &Path) -> Result<Vec<PathBuf>> {
    let dir_str = out_dir.display().to_string();
    std::fs::create_dir_all(out_dir).map_err(|e| Error::Io(dir_str, e))?;
    let mut written = Vec::with_capacity(ms.len());
    for m in ms {
        let path = out_dir.join(format!("{}.svg", m.scenario));
        let svg = scenario_svg(m);
        std::fs::write(&path, svg).map_err(|e| Error::Io(path.display().to_string(), e))?;
        written.push(path);
    }
    Ok(written)
}

fn diff_cell(d: &MetricDiff) -> String {
    let flag = if d.exceeded { " !" } else { "" };
    format!("{} ({}){}", thousands(d.current), pct(d), flag)
}

/// The metrics compared in at least one scenario.
fn compared(c: &Comparison) -> Vec<Metric> {
    Metric::ALL
        .into_iter()
        .filter(|m| {
            c.scenarios
                .iter()
                .any(|s| s.metrics.iter().any(|d| d.metric == *m))
        })
        .collect()
}

fn comparison_table(c: &Comparison) -> (Vec<&'static str>, Vec<Vec<String>>) {
    let metrics = compared(c);
    let mut header = vec!["scenario", "status"];
    header.extend(metrics.iter().map(|m| m.name()));
    let rows = c
        .scenarios
        .iter()
        .map(|s| {
            let mut row = vec![clean(&s.scenario), status_word(s.status).to_string()];
            row.extend(metrics.iter().map(|metric| {
                s.metrics
                    .iter()
                    .find(|d| d.metric == *metric)
                    .map(diff_cell)
                    .unwrap_or_else(|| "-".into())
            }));
            row
        })
        .collect();
    (header, rows)
}

fn exceeded_lines(s: &ScenarioDiff) -> Vec<String> {
    s.metrics
        .iter()
        .filter(|d| d.exceeded)
        .map(|d| {
            format!(
                "{}: {} -> {} ({}, {}; limit {})",
                d.metric.name(),
                thousands(d.baseline),
                thousands(d.current),
                delta(d),
                pct(d),
                d.limit.as_deref().unwrap_or("none")
            )
        })
        .collect()
}

/// Renders a comparison.
pub fn comparison(c: &Comparison, format: Format) -> Result<String> {
    Ok(match format {
        Format::Json => {
            serde_json::to_string_pretty(c).map_err(|e| Error::Json("compare".into(), e))? + "\n"
        }
        Format::Table => {
            let (header, rows) = comparison_table(c);
            let mut out = plain_table(&header, &rows);
            for s in c.scenarios.iter().filter(|s| s.status == Status::Regressed) {
                out.push_str(&format!("\nREGRESSION in {}:\n", s.scenario));
                for l in exceeded_lines(s) {
                    out.push_str(&format!("  {l}\n"));
                }
            }
            for w in &c.warnings {
                out.push_str(&format!("\nwarning: {w}\n"));
            }
            out
        }
        Format::Markdown => {
            let regressed = c
                .scenarios
                .iter()
                .filter(|s| s.status == Status::Regressed)
                .count();
            let mut out = String::from("### Burnrate fee report\n\n");
            if regressed == 0 {
                out.push_str("No threshold exceeded.\n\n");
            } else {
                out.push_str(&format!(
                    "**{regressed} scenario(s) exceeded their thresholds.**\n\n"
                ));
                for s in c.scenarios.iter().filter(|s| s.status == Status::Regressed) {
                    out.push_str(&format!("- `{}`\n", clean(&s.scenario)));
                    for l in exceeded_lines(s) {
                        out.push_str(&format!("  - {l}\n"));
                    }
                }
                out.push('\n');
            }
            out.push_str("<details><summary>Per-scenario table</summary>\n\n");
            let (header, rows) = comparison_table(c);
            out.push_str(&md_table(&header, &rows));
            out.push_str("\n`!` marks a metric over its threshold.\n\n</details>\n");
            for w in &c.warnings {
                out.push_str(&format!("\n> warning: {}\n", clean(w)));
            }
            out
        }
        Format::Svg => {
            return Err(Error::Format(
                "svg format is only supported by `burnrate report --format svg --out <dir>`".into(),
            ));
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousands_groups() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(1234567), "1,234,567");
        assert_eq!(thousands(-1000), "-1,000");
        assert_eq!(thousands(999), "999");
    }

    #[test]
    fn format_parse() {
        assert_eq!(Format::parse("MD").unwrap(), Format::Markdown);
        assert!(Format::parse("xml").is_err());
    }
}
