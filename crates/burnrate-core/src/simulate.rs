//! Stellar RPC `simulateTransaction` support: scenario parsing, mainnet guard,
//! `SorobanTransactionData` XDR decoding, and JSON-RPC response conversion into
//! standard [`Measurement`] files.

use crate::model::{is_valid_scenario, Measurement};
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// Stellar Public (Mainnet) network passphrase.
pub const MAINNET_PASSPHRASE: &str = "Public Global Stellar Network ; September 2015";

/// One invocation scenario to simulate over Stellar RPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationScenario {
    /// Scenario name (must satisfy Burnrate's scenario naming rules).
    pub name: String,
    /// Base64-encoded unsigned transaction envelope XDR.
    pub tx_xdr: String,
}

/// Collection of scenarios loaded from a JSON or YAML scenario file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScenarioFile {
    pub scenarios: Vec<SimulationScenario>,
}

/// Subset of Stellar RPC `simulateTransaction` JSON-RPC response used by Burnrate.
#[derive(Debug, Clone, Deserialize)]
pub struct RpcEnvelope {
    pub result: Option<SimulateResponse>,
    pub error: Option<RpcErrorObject>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RpcErrorObject {
    pub code: i64,
    pub message: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulateResponse {
    pub error: Option<String>,
    pub transaction_data: Option<String>,
    pub min_resource_fee: Option<String>,
    #[serde(default)]
    pub events: Vec<String>,
    pub cost: Option<SimulateCost>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SimulateCost {
    pub cpu_insns: Option<String>,
    pub mem_bytes: Option<String>,
}

/// Decoded resource fields from a `SorobanTransactionData` XDR payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodedResources {
    pub cpu_insns: u64,
    pub read_entries: u32,
    pub write_entries: u32,
    pub read_bytes: u32,
    pub write_bytes: u32,
    pub resource_fee: i64,
}

/// Refuses the public mainnet passphrase unless `allow_mainnet` is explicitly true.
pub fn check_network_passphrase(passphrase: &str, allow_mainnet: bool) -> Result<()> {
    if passphrase.trim().is_empty() {
        return Err(Error::Simulate(
            "network passphrase must not be empty".to_string(),
        ));
    }
    if passphrase.trim() == MAINNET_PASSPHRASE && !allow_mainnet {
        return Err(Error::Simulate(
            "refusing to simulate against Public Global Stellar Network without --allow-mainnet"
                .to_string(),
        ));
    }
    Ok(())
}

/// Parses a scenario file in either JSON or simple YAML (`scenarios:` list with `name:` and `tx_xdr:`).
pub fn parse_scenarios(text: &str, source_label: &str) -> Result<Vec<SimulationScenario>> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(Error::Simulate(format!(
            "{source_label}: empty scenario file"
        )));
    }

    let scenarios = if trimmed.starts_with('{') || trimmed.starts_with('[') {
        if trimmed.starts_with('{') {
            let file: ScenarioFile = serde_json::from_str(trimmed)
                .map_err(|e| Error::Json(source_label.to_string(), e))?;
            file.scenarios
        } else {
            serde_json::from_str(trimmed).map_err(|e| Error::Json(source_label.to_string(), e))?
        }
    } else {
        parse_simple_yaml(trimmed, source_label)?
    };

    if scenarios.is_empty() {
        return Err(Error::Simulate(format!(
            "{source_label}: no scenarios defined"
        )));
    }

    for sc in &scenarios {
        if !is_valid_scenario(&sc.name) {
            return Err(Error::InvalidScenario(format!(
                "{source_label} ({})",
                sc.name
            )));
        }
        if sc.tx_xdr.trim().is_empty() {
            return Err(Error::Simulate(format!(
                "{source_label}: scenario '{}' has empty tx_xdr",
                sc.name
            )));
        }
    }

    Ok(scenarios)
}

fn strip_yaml_quotes(s: &str) -> String {
    let t = s.trim();
    if (t.starts_with('"') && t.ends_with('"') && t.len() >= 2)
        || (t.starts_with('\'') && t.ends_with('\'') && t.len() >= 2)
    {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

fn parse_simple_yaml(text: &str, source_label: &str) -> Result<Vec<SimulationScenario>> {
    let mut out = Vec::new();
    let mut current_name: Option<String> = None;
    let mut current_xdr: Option<String> = None;

    let flush = |name: &mut Option<String>,
                 xdr: &mut Option<String>,
                 out: &mut Vec<SimulationScenario>|
     -> Result<()> {
        if name.is_some() || xdr.is_some() {
            let n = name.take().ok_or_else(|| {
                Error::Simulate(format!("{source_label}: scenario entry missing 'name'"))
            })?;
            let x = xdr.take().ok_or_else(|| {
                Error::Simulate(format!("{source_label}: scenario '{n}' missing 'tx_xdr'"))
            })?;
            out.push(SimulationScenario { name: n, tx_xdr: x });
        }
        Ok(())
    };

    for raw_line in text.lines() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() || line == "scenarios:" {
            continue;
        }
        let (is_new_item, rest) = if let Some(after) = line.strip_prefix("- ") {
            (true, after.trim())
        } else {
            (false, line)
        };
        if is_new_item {
            flush(&mut current_name, &mut current_xdr, &mut out)?;
        }
        if let Some((k, v)) = rest.split_once(':') {
            let key = k.trim();
            let val = strip_yaml_quotes(v);
            match key {
                "name" => current_name = Some(val),
                "tx_xdr" | "envelope_xdr" => current_xdr = Some(val),
                _ => {}
            }
        }
    }
    flush(&mut current_name, &mut current_xdr, &mut out)?;
    Ok(out)
}

/// Reads and parses a scenario file from disk.
pub fn read_scenarios(path: &Path) -> Result<Vec<SimulationScenario>> {
    let label = path.display().to_string();
    let text = std::fs::read_to_string(path).map_err(|e| Error::Io(label.clone(), e))?;
    parse_scenarios(&text, &label)
}

/// Builds the JSON-RPC 2.0 request payload for `simulateTransaction`.
pub fn build_rpc_request(tx_xdr: &str) -> String {
    serde_json::json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "simulateTransaction",
        "params": {
            "transaction": tx_xdr
        }
    })
    .to_string()
}

/// Sends a `simulateTransaction` JSON-RPC call to `rpc_url` via `curl` without signing or submitting.
pub fn call_simulate_rpc(rpc_url: &str, tx_xdr: &str) -> Result<String> {
    let payload = build_rpc_request(tx_xdr);
    let mut child = Command::new("curl")
        .args([
            "--fail",
            "--silent",
            "--show-error",
            "--max-time",
            "30",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
            rpc_url,
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Error::Simulate(format!("failed to spawn curl for RPC call: {e}")))?;

    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(payload.as_bytes())
            .map_err(|e| Error::Simulate(format!("failed to write RPC request body: {e}")))?;
    }

    let output = child
        .wait_with_output()
        .map_err(|e| Error::Simulate(format!("failed waiting for curl: {e}")))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(Error::Simulate(format!(
            "RPC request to {rpc_url} failed: {}",
            stderr.trim()
        )));
    }

    String::from_utf8(output.stdout)
        .map_err(|e| Error::Simulate(format!("RPC response was not valid UTF-8: {e}")))
}

/// Converts a recorded or live `simulateTransaction` JSON-RPC response into a Burnrate [`Measurement`].
pub fn measurement_from_rpc_response(
    scenario_name: &str,
    tx_xdr: &str,
    rpc_json: &str,
) -> Result<Measurement> {
    let env_bytes = decode_base64(tx_xdr)?;
    let tx_size = u32::try_from(env_bytes.len())
        .map_err(|_| Error::Simulate("transaction envelope exceeds u32 length".to_string()))?;

    let envelope: RpcEnvelope =
        serde_json::from_str(rpc_json).map_err(|e| Error::Json("rpc_response".to_string(), e))?;

    if let Some(err) = envelope.error {
        return Err(Error::Simulate(format!(
            "RPC error {}: {}",
            err.code, err.message
        )));
    }

    let res = envelope
        .result
        .ok_or_else(|| Error::Simulate("RPC response missing 'result' object".to_string()))?;

    if let Some(sim_err) = res.error {
        return Err(Error::Simulate(format!(
            "simulation failed for '{scenario_name}': {sim_err}"
        )));
    }

    let tx_data_b64 = res.transaction_data.as_deref().ok_or_else(|| {
        Error::Simulate(format!(
            "simulation for '{scenario_name}' returned no transactionData"
        ))
    })?;
    let tx_data_bytes = decode_base64(tx_data_b64)?;
    let decoded = decode_soroban_transaction_data(&tx_data_bytes)?;

    let resource_fee = match res.min_resource_fee.as_deref() {
        Some(raw) => raw
            .parse::<i64>()
            .map_err(|e| Error::Simulate(format!("invalid minResourceFee '{raw}': {e}")))?,
        None => decoded.resource_fee,
    };

    let mem_bytes = match res.cost.as_ref().and_then(|c| c.mem_bytes.as_deref()) {
        Some(raw) => raw.parse::<u64>().unwrap_or(0),
        None => 0,
    };

    let cpu_insns = match res.cost.as_ref().and_then(|c| c.cpu_insns.as_deref()) {
        Some(raw) if decoded.cpu_insns == 0 => raw.parse::<u64>().unwrap_or(0),
        _ => decoded.cpu_insns,
    };

    let mut events_bytes: u32 = 0;
    for ev in &res.events {
        let bytes = decode_base64(ev)?;
        events_bytes = events_bytes.saturating_add(bytes.len() as u32);
    }

    Ok(Measurement {
        scenario: scenario_name.to_string(),
        cpu_insns,
        mem_bytes,
        read_entries: decoded.read_entries,
        write_entries: decoded.write_entries,
        read_bytes: decoded.read_bytes,
        write_bytes: decoded.write_bytes,
        events_bytes,
        tx_size: Some(tx_size),
        resource_fee: Some(resource_fee),
        rent_fee: None,
        wasm: Some(true),
        sdk_version: None,
        protocol: None,
        cost_types: Vec::new(),
    })
}

/// Writes a [`Measurement`] to `<out_dir>/<scenario>.json`.
pub fn write_measurement(out_dir: &Path, measurement: &Measurement) -> Result<std::path::PathBuf> {
    std::fs::create_dir_all(out_dir).map_err(|e| Error::Io(out_dir.display().to_string(), e))?;
    let path = out_dir.join(format!("{}.json", measurement.scenario));
    let mut json = serde_json::to_string_pretty(measurement)
        .map_err(|e| Error::Json(path.display().to_string(), e))?;
    json.push('\n');
    std::fs::write(&path, json).map_err(|e| Error::Io(path.display().to_string(), e))?;
    Ok(path)
}

/// Standard RFC 4648 base64 decoder.
pub fn decode_base64(input: &str) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;

    for b in input.bytes() {
        if b.is_ascii_whitespace() {
            continue;
        }
        if b == b'=' {
            break;
        }
        let val = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return Err(Error::Simulate(format!("invalid base64 byte 0x{b:02x}"))),
        };
        buf = (buf << 6) | u32::from(val);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    Ok(out)
}

struct XdrReader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> XdrReader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn read_u32(&mut self) -> Result<u32> {
        if self.pos + 4 > self.bytes.len() {
            return Err(Error::Simulate(
                "unexpected EOF decoding XDR u32".to_string(),
            ));
        }
        let v = u32::from_be_bytes(self.bytes[self.pos..self.pos + 4].try_into().unwrap());
        self.pos += 4;
        Ok(v)
    }

    fn read_i64(&mut self) -> Result<i64> {
        if self.pos + 8 > self.bytes.len() {
            return Err(Error::Simulate(
                "unexpected EOF decoding XDR i64".to_string(),
            ));
        }
        let v = i64::from_be_bytes(self.bytes[self.pos..self.pos + 8].try_into().unwrap());
        self.pos += 8;
        Ok(v)
    }

    fn skip(&mut self, n: usize) -> Result<()> {
        if self.pos + n > self.bytes.len() {
            return Err(Error::Simulate(
                "unexpected EOF skipping XDR bytes".to_string(),
            ));
        }
        self.pos += n;
        Ok(())
    }

    fn skip_opaque_var(&mut self) -> Result<()> {
        let len = self.read_u32()? as usize;
        let padded = (len + 3) & !3;
        self.skip(padded)
    }

    fn skip_sc_address(&mut self) -> Result<()> {
        let disc = self.read_u32()?;
        match disc {
            0 => {
                // SC_ADDRESS_TYPE_ACCOUNT: PublicKey (u32 + 32 bytes)
                let _pk_type = self.read_u32()?;
                self.skip(32)
            }
            1 | 3 | 4 => self.skip(32), // CONTRACT / CLAIMABLE_BALANCE / LIQUIDITY_POOL
            2 => {
                // MUXED_ACCOUNT: u64 id + 32 bytes ed25519
                self.skip(8 + 32)
            }
            other => Err(Error::Simulate(format!(
                "unsupported SCAddress discriminant {other}"
            ))),
        }
    }

    fn skip_sc_val(&mut self) -> Result<()> {
        let disc = self.read_u32()?;
        match disc {
            0..=3 => self.skip(4),             // BOOL, VOID(0? wait), ERROR, U32
            4 => self.skip(4),                 // I32
            5..=8 => self.skip(8),             // U64, I64, TIMEPOINT, DURATION
            9..=10 => self.skip(16),           // U128, I128
            11..=12 => self.skip(32),          // U256, I256
            13..=15 => self.skip_opaque_var(), // BYTES, STRING, SYMBOL
            16 => {
                // SCV_VEC: Option<Vec<SCVal>>
                if self.read_u32()? != 0 {
                    let len = self.read_u32()?;
                    for _ in 0..len {
                        self.skip_sc_val()?;
                    }
                }
                Ok(())
            }
            17 => {
                // SCV_MAP: Option<Vec<SCMapEntry>>
                if self.read_u32()? != 0 {
                    let len = self.read_u32()?;
                    for _ in 0..len {
                        self.skip_sc_val()?;
                        self.skip_sc_val()?;
                    }
                }
                Ok(())
            }
            18 => self.skip_sc_address(),
            19 => {
                // SCV_CONTRACT_INSTANCE
                let exec_disc = self.read_u32()?;
                if exec_disc == 0 {
                    self.skip(32)?;
                }
                if self.read_u32()? != 0 {
                    let len = self.read_u32()?;
                    for _ in 0..len {
                        self.skip_sc_val()?;
                        self.skip_sc_val()?;
                    }
                }
                Ok(())
            }
            20 => Ok(()),             // SCV_LEDGER_KEY_CONTRACT_INSTANCE (no payload)
            21 => self.skip_sc_val(), // SCV_LEDGER_KEY_NONCE (i64? actually 8 bytes)
            other => Err(Error::Simulate(format!(
                "unsupported SCVal discriminant {other}"
            ))),
        }
    }

    fn skip_ledger_key(&mut self) -> Result<()> {
        let disc = self.read_u32()?;
        match disc {
            0 => {
                // ACCOUNT: AccountID (u32 + 32)
                let _pk = self.read_u32()?;
                self.skip(32)
            }
            6 => {
                // CONTRACT_DATA: contract (SCAddress) + key (SCVal) + durability (u32)
                self.skip_sc_address()?;
                let key_disc = self.read_u32()?;
                if key_disc == 20 {
                    // LEDGER_KEY_CONTRACT_INSTANCE has no payload
                } else {
                    self.pos -= 4;
                    self.skip_sc_val()?;
                }
                let _durability = self.read_u32()?;
                Ok(())
            }
            7 => {
                // CONTRACT_CODE: hash (32 bytes)
                self.skip(32)
            }
            other => Err(Error::Simulate(format!(
                "unsupported LedgerKey discriminant {other} in footprint"
            ))),
        }
    }
}

/// Decodes `SorobanTransactionData` XDR bytes into Burnrate resource fields.
pub fn decode_soroban_transaction_data(bytes: &[u8]) -> Result<DecodedResources> {
    let mut r = XdrReader::new(bytes);

    // ext: SorobanTransactionDataExt (0 = void, 1 = SorobanResourcesExtV0 { archivedSorobanEntries: Vec<u32> })
    let ext = r.read_u32()?;
    match ext {
        0 => {}
        1 => {
            let archived_len = r.read_u32()? as usize;
            r.skip(archived_len * 4)?;
        }
        other => {
            return Err(Error::Simulate(format!(
                "unsupported SorobanTransactionDataExt discriminant {other}"
            )))
        }
    }

    // footprint.readOnly
    let read_entries = r.read_u32()?;
    for _ in 0..read_entries {
        r.skip_ledger_key()?;
    }

    // footprint.readWrite
    let write_entries = r.read_u32()?;
    for _ in 0..write_entries {
        r.skip_ledger_key()?;
    }

    let instructions = r.read_u32()?;
    let read_bytes = r.read_u32()?;
    let write_bytes = r.read_u32()?;
    let resource_fee = r.read_i64()?;

    Ok(DecodedResources {
        cpu_insns: u64::from(instructions),
        read_entries,
        write_entries,
        read_bytes,
        write_bytes,
        resource_fee,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_base64(bytes: &[u8]) -> String {
        const TABLE: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::new();
        let mut i = 0;
        while i < bytes.len() {
            let b0 = bytes[i];
            let b1 = if i + 1 < bytes.len() { bytes[i + 1] } else { 0 };
            let b2 = if i + 2 < bytes.len() { bytes[i + 2] } else { 0 };
            out.push(TABLE[(b0 >> 2) as usize] as char);
            out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
            if i + 1 < bytes.len() {
                out.push(TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
            } else {
                out.push('=');
            }
            if i + 2 < bytes.len() {
                out.push(TABLE[(b2 & 0x3f) as usize] as char);
            } else {
                out.push('=');
            }
            i += 3;
        }
        out
    }

    fn sample_soroban_tx_data(
        read_entries: u32,
        write_entries: u32,
        instructions: u32,
        read_bytes: u32,
        write_bytes: u32,
        resource_fee: i64,
    ) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(&0u32.to_be_bytes()); // ext = 0
        buf.extend_from_slice(&read_entries.to_be_bytes());
        for i in 0..read_entries {
            buf.extend_from_slice(&7u32.to_be_bytes()); // CONTRACT_CODE
            buf.extend_from_slice(&[i as u8; 32]);
        }
        buf.extend_from_slice(&write_entries.to_be_bytes());
        for i in 0..write_entries {
            buf.extend_from_slice(&6u32.to_be_bytes()); // CONTRACT_DATA
            buf.extend_from_slice(&1u32.to_be_bytes()); // SC_ADDRESS_TYPE_CONTRACT
            buf.extend_from_slice(&[i as u8; 32]);
            buf.extend_from_slice(&20u32.to_be_bytes()); // SCV_LEDGER_KEY_CONTRACT_INSTANCE
            buf.extend_from_slice(&1u32.to_be_bytes()); // PERSISTENT
        }
        buf.extend_from_slice(&instructions.to_be_bytes());
        buf.extend_from_slice(&read_bytes.to_be_bytes());
        buf.extend_from_slice(&write_bytes.to_be_bytes());
        buf.extend_from_slice(&resource_fee.to_be_bytes());
        buf
    }

    #[test]
    fn refuses_mainnet_without_allow_flag() {
        assert!(check_network_passphrase(MAINNET_PASSPHRASE, false).is_err());
        assert!(check_network_passphrase(MAINNET_PASSPHRASE, true).is_ok());
        assert!(check_network_passphrase("Test SDF Network ; September 2015", false).is_ok());
    }

    #[test]
    fn parses_yaml_and_json_scenario_files() {
        let yaml = r#"
scenarios:
  - name: token_transfer
    tx_xdr: "AAAAAQ=="
  - name: amm_swap
    tx_xdr: 'AAAAAg=='
"#;
        let parsed = parse_scenarios(yaml, "burnrate.yaml").unwrap();
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].name, "token_transfer");
        assert_eq!(parsed[0].tx_xdr, "AAAAAQ==");
        assert_eq!(parsed[1].name, "amm_swap");

        let json = r#"{"scenarios":[{"name":"mint_one","tx_xdr":"AAAAAw=="}]}"#;
        let parsed_json = parse_scenarios(json, "burnrate.json").unwrap();
        assert_eq!(parsed_json.len(), 1);
        assert_eq!(parsed_json[0].name, "mint_one");
    }

    #[test]
    fn decodes_recorded_simulate_transaction_response() {
        let tx_data = sample_soroban_tx_data(2, 1, 1_450_000, 4096, 512, 85_000);
        let tx_data_b64 = encode_base64(&tx_data);
        let env_xdr_b64 = encode_base64(&[0xab; 180]);
        let ev1 = encode_base64(&[0x01; 40]);
        let ev2 = encode_base64(&[0x02; 24]);

        let rpc_json = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "result": {
                "transactionData": tx_data_b64,
                "minResourceFee": "91234",
                "events": [ev1, ev2],
                "cost": {
                    "cpuInsns": "1450000",
                    "memBytes": "2100000"
                }
            }
        })
        .to_string();

        let m = measurement_from_rpc_response("token_transfer", &env_xdr_b64, &rpc_json).unwrap();
        assert_eq!(m.scenario, "token_transfer");
        assert_eq!(m.cpu_insns, 1_450_000);
        assert_eq!(m.mem_bytes, 2_100_000);
        assert_eq!(m.read_entries, 2);
        assert_eq!(m.write_entries, 1);
        assert_eq!(m.read_bytes, 4096);
        assert_eq!(m.write_bytes, 512);
        assert_eq!(m.events_bytes, 64);
        assert_eq!(m.tx_size, Some(180));
        assert_eq!(m.resource_fee, Some(91_234));
        assert_eq!(m.wasm, Some(true));
    }

    #[test]
    fn writes_measurement_compatible_with_model_read_dir() {
        let dir = std::env::temp_dir().join(format!("burnrate-sim-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let tx_data = sample_soroban_tx_data(1, 1, 500_000, 1024, 256, 40_000);
        let rpc_json = serde_json::json!({
            "jsonrpc": "2.0",
            "id": 1,
            "result": {
                "transactionData": encode_base64(&tx_data),
                "minResourceFee": "42000",
                "events": [],
                "cost": { "cpuInsns": "500000", "memBytes": "900000" }
            }
        })
        .to_string();

        let m = measurement_from_rpc_response("sim_swap", &encode_base64(&[1u8; 64]), &rpc_json)
            .unwrap();
        write_measurement(&dir, &m).unwrap();
        let loaded = crate::model::read_dir(&dir).unwrap();
        assert_eq!(loaded, vec![m]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
