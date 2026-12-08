# Changelog

This project follows [Semantic Versioning](https://semver.org/). No release has been tagged yet.

## Unreleased

### Added

- `burnrate` helper crate recording `env.cost_estimate()` per scenario, with a host cost type breakdown.
- `burnrate-core`: result model, baseline file, threshold grammar, comparison and renderers.
- `burnrate` CLI with `baseline`, `compare` and `report` (table, JSON, Markdown).
- Example token contract and an offline walkthrough that proves the gate fails on a regression.
- Measurement files with scenario names outside `A-Z a-z 0-9 - _ .` are rejected when read.
- Reports explain that host cost types come from the test budget and can add up to more than `cpu`.
- CI checks that the Wasm run of the example produced Wasm measurements.
- `scripts/testnet-check.sh` compares test-mode numbers with testnet `simulateTransaction`.
- `scripts/create-issues.sh` and `docs/wave-issues.md` for Stellar Wave issues.
- GitBook documentation in `docs/` (`SUMMARY.md`).
