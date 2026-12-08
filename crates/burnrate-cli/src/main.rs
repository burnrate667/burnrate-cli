//! The `burnrate` command line tool.

use burnrate_core::render::{self, Format};
use burnrate_core::{model, threshold, Baseline, Thresholds};
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;

/// Soroban fee profiler with a CI gate on fee regressions.
#[derive(Parser)]
#[command(name = "burnrate", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Store the current measurements as the baseline.
    Baseline {
        /// Directory with measurement files written by `burnrate::record`.
        /// [default: $CARGO_TARGET_DIR/burnrate or target/burnrate]
        #[arg(long, env = "BURNRATE_DIR")]
        from: Option<PathBuf>,
        /// Baseline file to write.
        #[arg(long, default_value = ".burnrate/baseline.json")]
        out: PathBuf,
    },
    /// Compare current measurements to the baseline; exit 1 when a threshold is exceeded.
    Compare {
        /// Directory with the current measurement files.
        /// [default: $CARGO_TARGET_DIR/burnrate or target/burnrate]
        #[arg(long, env = "BURNRATE_DIR")]
        from: Option<PathBuf>,
        /// Committed baseline file.
        #[arg(long, default_value = ".burnrate/baseline.json")]
        baseline: PathBuf,
        /// Comma separated limits, e.g. `cpu:+5%,fee:+10%,write_bytes:+0`.
        #[arg(long, default_value = threshold::DEFAULT)]
        threshold: String,
        /// Output format: table, json or md.
        #[arg(long, default_value = "table")]
        format: String,
        /// Also fail when a baseline scenario was not measured.
        #[arg(long)]
        fail_on_missing: bool,
    },
    /// Print a per-dimension breakdown of the current measurements.
    Report {
        /// Directory with measurement files.
        /// [default: $CARGO_TARGET_DIR/burnrate or target/burnrate]
        #[arg(long, env = "BURNRATE_DIR")]
        from: Option<PathBuf>,
        /// Output format: table, json, md or svg.
        #[arg(long, default_value = "table")]
        format: String,
        /// Directory to write per-scenario SVG files when `--format svg` is used.
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

/// Mirrors where `burnrate::record` writes when `--from` is not given.
fn measurements_dir(from: Option<PathBuf>) -> PathBuf {
    from.unwrap_or_else(|| {
        let target = std::env::var_os("CARGO_TARGET_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("target"));
        target.join("burnrate")
    })
}

fn run(cli: Cli) -> burnrate_core::Result<ExitCode> {
    match cli.command {
        Command::Baseline { from, out } => {
            let ms = model::read_dir(&measurements_dir(from))?;
            let n = ms.len();
            Baseline::new(ms).write(&out)?;
            println!("Wrote baseline with {n} scenario(s) to {}", out.display());
            Ok(ExitCode::SUCCESS)
        }
        Command::Compare {
            from,
            baseline,
            threshold,
            format,
            fail_on_missing,
        } => {
            let format = Format::parse(&format)?;
            let thresholds = Thresholds::parse(&threshold)?;
            let base = Baseline::read(&baseline)?;
            let current = model::read_dir(&measurements_dir(from))?;
            let cmp = burnrate_core::compare(&base, &current, &thresholds);
            print!("{}", render::comparison(&cmp, format)?);
            let failed = cmp.has_regressions() || (fail_on_missing && cmp.has_removed());
            Ok(if failed {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            })
        }
        Command::Report { from, format, out } => {
            let format = Format::parse(&format)?;
            let ms = model::read_dir(&measurements_dir(from))?;
            if format == Format::Svg {
                let out_dir = out.ok_or_else(|| {
                    burnrate_core::Error::Format("svg report requires --out <dir>".into())
                })?;
                let written = render::write_svg_reports(&ms, &out_dir)?;
                println!(
                    "Wrote {} SVG chart(s) to {}",
                    written.len(),
                    out_dir.display()
                );
            } else {
                print!("{}", render::report(&ms, format)?);
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
