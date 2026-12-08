# File formats

All files are UTF-8 JSON. The examples below are real output from the example contract
(`soroban-sdk` 30.0.0, native registration), shortened where marked.

## Measurement file: `target/burnrate/<scenario>.json`

Written by `burnrate::record`. One file per scenario.

```json
{
  "scenario": "token_transfer",
  "cpu_insns": 61704,
  "mem_bytes": 9557,
  "read_entries": 5,
  "write_entries": 3,
  "read_bytes": 0,
  "write_bytes": 360,
  "events_bytes": 0,
  "tx_size": null,
  "resource_fee": 12541,
  "rent_fee": 2202439,
  "wasm": false,
  "sdk_version": "30.0.0",
  "protocol": 30,
  "cost_types": [
    { "name": "ValSer", "cpu_insns": 25958, "mem_bytes": 31050 },
    { "name": "MemAlloc", "cpu_insns": 25380, "mem_bytes": 9557 }
  ]
}
```

(`cost_types` shortened.)

| Field | Type | Required | Meaning |
|---|---|---|---|
| `scenario` | string | yes | 1 to 100 of `A-Z a-z 0-9 - _ .`; files with other names are rejected |
| `cpu_insns`, `mem_bytes` | integer | yes | CPU instructions, memory bytes |
| `read_entries`, `write_entries` | integer | yes | Ledger entries read (memory and disk) and written |
| `read_bytes`, `write_bytes` | integer | yes | Disk bytes read, bytes written |
| `events_bytes` | integer | yes | Contract event bytes |
| `tx_size` | integer or null | no | Transaction size; always null in test mode |
| `resource_fee` | integer or null | no | Estimated resource fee without rent, stroops |
| `rent_fee` | integer or null | no | Estimated rent, stroops |
| `wasm` | boolean | no | `true` if the Wasm VM executed |
| `sdk_version` | string | no | `soroban-sdk` version from `Cargo.lock` |
| `protocol` | integer | no | Ledger protocol version of the test environment |
| `cost_types` | array | no | Host cost types, most CPU first. From the test budget, which also meters harness work: totals can exceed `cpu_insns` |

## Baseline file: `.burnrate/baseline.json`

Written by `burnrate baseline`, committed to the repository.

```json
{
  "schema_version": 1,
  "metadata": {
    "sdk_version": "30.0.0",
    "protocol": 30
  },
  "measurements": [
    {
      "scenario": "token_mint",
      "cpu_insns": 38319,
      "mem_bytes": 5944,
      "read_entries": 4,
      "write_entries": 2,
      "read_bytes": 0,
      "write_bytes": 216,
      "events_bytes": 0,
      "tx_size": null,
      "resource_fee": 8338,
      "rent_fee": 2202439,
      "wasm": false,
      "sdk_version": "30.0.0",
      "protocol": 30
    }
  ]
}
```

(Second measurement omitted.) Measurements are sorted by scenario and carry no `cost_types`.
`schema_version` must be `1`; other values are rejected with exit code 2.

## Comparison: `burnrate compare --format json`

```json
{
  "scenarios": [
    {
      "scenario": "token_transfer",
      "status": "regressed",
      "metrics": [
        {
          "metric": "cpu",
          "baseline": 61704,
          "current": 124057,
          "delta": 62353,
          "percent": 101.05179566964864,
          "limit": "+5%",
          "exceeded": true
        }
      ]
    }
  ],
  "warnings": []
}
```

(Shortened to one scenario and one metric.)

| Field | Meaning |
|---|---|
| `status` | `ok`, `regressed`, `new` or `removed` (see [Measurement lifecycle](../concepts/lifecycle.md)) |
| `metrics` | One entry per metric present in both files; empty for `new` and `removed` |
| `percent` | Relative change; `null` when the baseline is 0 |
| `limit` | The threshold that applied, or `null` |
| `exceeded` | Whether this metric failed the gate |
| `warnings` | SDK, protocol or native/Wasm mismatches, missing scenarios, thresholds without a value |

## Report: `burnrate report --format json`

An array of measurement objects as above, sorted by scenario.

## JSON Schemas

Each format below is specified using JSON Schema Draft 2020-12.

### Measurement schema

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "BurnrateMeasurement",
  "type": "object",
  "required": [
    "scenario",
    "cpu_insns",
    "mem_bytes",
    "read_entries",
    "write_entries",
    "read_bytes",
    "write_bytes",
    "events_bytes"
  ],
  "properties": {
    "scenario": { "type": "string", "minLength": 1, "maxLength": 100, "pattern": "^[A-Za-z0-9._-]+$" },
    "cpu_insns": { "type": "integer", "minimum": 0 },
    "mem_bytes": { "type": "integer", "minimum": 0 },
    "read_entries": { "type": "integer", "minimum": 0 },
    "write_entries": { "type": "integer", "minimum": 0 },
    "read_bytes": { "type": "integer", "minimum": 0 },
    "write_bytes": { "type": "integer", "minimum": 0 },
    "events_bytes": { "type": "integer", "minimum": 0 },
    "tx_size": { "type": ["integer", "null"], "minimum": 0 },
    "resource_fee": { "type": ["integer", "null"] },
    "rent_fee": { "type": ["integer", "null"] },
    "wasm": { "type": ["boolean", "null"] },
    "sdk_version": { "type": ["string", "null"] },
    "protocol": { "type": ["integer", "null"], "minimum": 0 },
    "cost_types": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["name", "cpu_insns", "mem_bytes"],
        "properties": {
          "name": { "type": "string" },
          "cpu_insns": { "type": "integer", "minimum": 0 },
          "mem_bytes": { "type": "integer", "minimum": 0 }
        }
      }
    }
  }
}
```

### Baseline schema

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "BurnrateBaseline",
  "type": "object",
  "required": ["schema_version", "measurements"],
  "properties": {
    "schema_version": { "type": "integer", "const": 1 },
    "metadata": {
      "type": "object",
      "properties": {
        "sdk_version": { "type": ["string", "null"] },
        "protocol": { "type": ["integer", "null"], "minimum": 0 }
      }
    },
    "measurements": {
      "type": "array",
      "items": { "type": "object" }
    }
  }
}
```

### Comparison schema

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "BurnrateComparison",
  "type": "object",
  "required": ["scenarios", "warnings"],
  "properties": {
    "scenarios": {
      "type": "array",
      "items": {
        "type": "object",
        "required": ["scenario", "status", "metrics"],
        "properties": {
          "scenario": { "type": "string" },
          "status": { "type": "string", "enum": ["ok", "regressed", "new", "removed"] },
          "metrics": {
            "type": "array",
            "items": {
              "type": "object",
              "required": ["metric", "baseline", "current", "delta", "percent", "limit", "exceeded"],
              "properties": {
                "metric": {
                  "type": "string",
                  "enum": ["cpu", "mem", "read_entries", "write_entries", "read_bytes", "write_bytes", "events_bytes", "tx_size", "fee", "rent"]
                },
                "baseline": { "type": "integer" },
                "current": { "type": "integer" },
                "delta": { "type": "integer" },
                "percent": { "type": ["number", "null"] },
                "limit": { "type": ["string", "null"] },
                "exceeded": { "type": "boolean" }
              }
            }
          }
        }
      }
    },
    "warnings": {
      "type": "array",
      "items": { "type": "string" }
    }
  }
}
```

## Compatibility promise

Until 1.0, fields may be added. Existing fields keep their meaning; a breaking change to the baseline
raises `schema_version`.
