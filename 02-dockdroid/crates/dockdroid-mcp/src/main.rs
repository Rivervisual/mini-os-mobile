//! dockdroid-mcp: MCP server ringan (JSON-RPC 2.0 stdio, tanpa tokio) untuk debugging
//! aplikasi & memori di dalam DockDroid (default read-only).

use std::fs;
use std::io::{self, BufRead, Write};

use dockdroid_mem::reader::ProcessReader;
use dockdroid_mem::{narrow_scan, read_process_mem, scan_chunk, ValueType};
use serde_json::{json, Value};

const PROTO_VERSION: &str = "2024-11-05";

#[derive(Default)]
struct Session {
    last_pid: Option<i32>,
    candidates: Vec<u64>,
}

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());
    let mut session = Session::default();

    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let t = line.trim();
        if t.is_empty() {
            continue;
        }
        let Ok(req) = serde_json::from_str::<Value>(t) else {
            continue;
        };
        let id = req.get("id").cloned();
        let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or(Value::Null);

        // Notifications (tanpa id) tidak butuh balasan.
        let Some(id) = id else {
            continue;
        };

        let resp = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": PROTO_VERSION,
                    "capabilities": { "tools": {} },
                    "serverInfo": {
                        "name": "dockdroid-mcp",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }
            }),
            "ping" => json!({ "jsonrpc": "2.0", "id": id, "result": {} }),
            "tools/list" => json!({ "jsonrpc": "2.0", "id": id, "result": { "tools": tools_schema() } }),
            "tools/call" => {
                let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                match call_tool(&mut session, name, &args) {
                    Ok(text) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": { "content": [{ "type": "text", "text": text }] }
                    }),
                    Err(err) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": { "isError": true, "content": [{ "type": "text", "text": err }] }
                    }),
                }
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("method not found: {method}") }
            }),
        };

        if let Ok(s) = serde_json::to_string(&resp) {
            let _ = writeln!(out, "{s}");
            let _ = out.flush();
        }
    }
}

fn tools_schema() -> Value {
    json!([
        {
            "name": "list_apps",
            "description": "Daftar proses aktif beserta PID, RSS/PSS (KB), dan cmdline.",
            "inputSchema": { "type": "object", "properties": { "filter": { "type": "string" } } }
        },
        {
            "name": "memory_summary",
            "description": "Ringkasan MemAvailable, ZRAM, dan PSI memory.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "list_maps",
            "description": "Baca region /proc/<pid>/maps (default hanya rw-p scannable).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "pid": { "type": "integer" },
                    "scannable_only": { "type": "boolean" },
                    "limit": { "type": "integer" }
                },
                "required": ["pid"]
            }
        },
        {
            "name": "scan_value",
            "description": "Scan awal nilai (i32/i64/f32) pada region rw-p proses (read-only).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "pid": { "type": "integer" },
                    "kind": { "type": "string", "enum": ["i32", "i64", "f32"] },
                    "value": { "type": "number" },
                    "max_hits": { "type": "integer" }
                },
                "required": ["pid", "kind", "value"]
            }
        },
        {
            "name": "narrow_scan",
            "description": "Filter ulang kandidat alamat dari scan_value sebelumnya dengan nilai baru.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "kind": { "type": "string", "enum": ["i32", "i64", "f32"] },
                    "value": { "type": "number" }
                },
                "required": ["kind", "value"]
            }
        },
        {
            "name": "read_mem",
            "description": "Baca memori read-only (hexdump + preview) pada alamat hex (mis. 0x12c00000).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "pid": { "type": "integer" },
                    "addr": { "type": "string" },
                    "len": { "type": "integer" }
                },
                "required": ["pid", "addr"]
            }
        },
        {
            "name": "freeze",
            "description": "Bekukan cgroup DockDroid agar snapshot memori konsisten (CPU 0%).",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "thaw",
            "description": "Bangunkan kembali cgroup DockDroid.",
            "inputSchema": { "type": "object", "properties": {} }
        }
    ])
}

fn parse_value(kind: &str, val: &Value) -> Result<ValueType, String> {
    match kind {
        "i32" => Ok(ValueType::I32(val.as_i64().ok_or("value harus angka")? as i32)),
        "i64" => Ok(ValueType::I64(val.as_i64().ok_or("value harus angka")?)),
        "f32" => Ok(ValueType::F32(val.as_f64().ok_or("value harus angka")? as f32)),
        _ => Err(format!("kind tidak didukung: {kind}")),
    }
}

fn parse_hex_addr(s: &str) -> Result<u64, String> {
    let clean = s.trim().trim_start_matches("0x").trim_start_matches("0X");
    u64::from_str_radix(clean, 16).map_err(|_| format!("alamat hex tidak valid: {s}"))
}

fn call_tool(session: &mut Session, name: &str, args: &Value) -> Result<String, String> {
    match name {
        "list_apps" => {
            let filter = args.get("filter").and_then(|v| v.as_str()).unwrap_or("").to_ascii_lowercase();
            let mut rows = Vec::new();
            if let Ok(entries) = fs::read_dir("/proc") {
                for ent in entries.flatten() {
                    let fname = ent.file_name().to_string_lossy().to_string();
                    let Ok(pid) = fname.parse::<u32>() else { continue };
                    let cmd = fs::read(ent.path().join("cmdline"))
                        .map(|b| String::from_utf8_lossy(&b).replace('\0', " ").trim().to_string())
                        .unwrap_or_default();
                    if cmd.is_empty() {
                        continue;
                    }
                    if !filter.is_empty() && !cmd.to_ascii_lowercase().contains(&filter) {
                        continue;
                    }
                    let pss_kb = fs::read_to_string(ent.path().join("smaps_rollup"))
                        .ok()
                        .and_then(|s| {
                            s.lines()
                                .find_map(|l| l.strip_prefix("Pss:"))
                                .and_then(|v| v.trim().trim_end_matches("kB").trim().parse::<u64>().ok())
                        })
                        .unwrap_or(0);
                    rows.push((pss_kb, pid, cmd));
                }
            }
            rows.sort_by(|a, b| b.0.cmp(&a.0));
            let lines: Vec<String> = rows
                .into_iter()
                .take(40)
                .map(|(pss, pid, cmd)| format!("pid={pid:<6} pss={pss:>7}KB  {cmd}"))
                .collect();
            Ok(lines.join("\n"))
        }
        "memory_summary" => {
            let meminfo = fs::read_to_string("/proc/meminfo").unwrap_or_default();
            let picked: Vec<&str> = meminfo
                .lines()
                .filter(|l| l.starts_with("MemTotal:") || l.starts_with("MemAvailable:") || l.starts_with("SwapTotal:") || l.starts_with("SwapFree:"))
                .collect();
            let zram = fs::read_to_string("/sys/block/zram0/mm_stat").unwrap_or_else(|_| "n/a".into());
            let psi = dockdroid_power::psi_memory_avg10()
                .map(|v| format!("{v:.2}"))
                .unwrap_or_else(|| "n/a".into());
            Ok(format!("{}\nzram_mm_stat: {}\npsi_avg10: {}", picked.join("\n"), zram.trim(), psi))
        }
        "list_maps" => {
            let pid = args.get("pid").and_then(|v| v.as_i64()).ok_or("pid diperlukan")? as i32;
            let scannable_only = args.get("scannable_only").and_then(|v| v.as_bool()).unwrap_or(true);
            let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(60) as usize;
            let reader = ProcessReader::new(pid);
            let maps = reader.maps().map_err(|e| e.to_string())?;
            let lines: Vec<String> = maps
                .into_iter()
                .filter(|m| !scannable_only || m.is_scannable())
                .take(limit)
                .map(|m| format!("0x{:x}-0x{:x} {} ({} KB) {}", m.start, m.end, m.perms, m.len() / 1024, m.pathname))
                .collect();
            Ok(lines.join("\n"))
        }
        "scan_value" => {
            let pid = args.get("pid").and_then(|v| v.as_i64()).ok_or("pid diperlukan")? as i32;
            let kind = args.get("kind").and_then(|v| v.as_str()).ok_or("kind diperlukan")?;
            let val = args.get("value").ok_or("value diperlukan")?;
            let max_hits = args.get("max_hits").and_then(|v| v.as_u64()).unwrap_or(1000) as usize;
            let target = parse_value(kind, val)?;

            let reader = ProcessReader::new(pid);
            let maps = reader.maps().map_err(|e| e.to_string())?;
            let mut hits = Vec::new();
            const CHUNK: u64 = 1024 * 1024;
            'outer: for r in maps.into_iter().filter(|m| m.is_scannable()) {
                let mut cur = r.start;
                while cur < r.end {
                    let sz = (r.end - cur).min(CHUNK) as usize;
                    if let Ok(data) = read_process_mem(pid, cur, sz) {
                        let rem = max_hits.saturating_sub(hits.len());
                        hits.extend(scan_chunk(cur, &data, &target, rem));
                        if hits.len() >= max_hits {
                            break 'outer;
                        }
                    }
                    cur += sz as u64;
                }
            }
            session.last_pid = Some(pid);
            session.candidates = hits;
            let preview: Vec<String> = session.candidates.iter().take(25).map(|a| format!("0x{a:x}")).collect();
            Ok(format!("found={} (showing {})\n{}", session.candidates.len(), preview.len(), preview.join("\n")))
        }
        "narrow_scan" => {
            let pid = session.last_pid.ok_or("belum ada scan_value sebelumnya")?;
            let kind = args.get("kind").and_then(|v| v.as_str()).ok_or("kind diperlukan")?;
            let val = args.get("value").ok_or("value diperlukan")?;
            let target = parse_value(kind, val)?;
            let next = narrow_scan(&session.candidates, &target, |addr, len| read_process_mem(pid, addr, len).ok());
            session.candidates = next;
            let preview: Vec<String> = session.candidates.iter().take(25).map(|a| format!("0x{a:x}")).collect();
            Ok(format!("remaining={} (showing {})\n{}", session.candidates.len(), preview.len(), preview.join("\n")))
        }
        "read_mem" => {
            let pid = args.get("pid").and_then(|v| v.as_i64()).ok_or("pid diperlukan")? as i32;
            let addr = parse_hex_addr(args.get("addr").and_then(|v| v.as_str()).ok_or("addr diperlukan")?)?;
            let len = (args.get("len").and_then(|v| v.as_u64()).unwrap_or(64) as usize).min(4096);
            let data = read_process_mem(pid, addr, len).map_err(|e| e.to_string())?;
            let mut out = Vec::new();
            for (i, chunk) in data.chunks(16).enumerate() {
                let hex: Vec<String> = chunk.iter().map(|b| format!("{b:02x}")).collect();
                out.push(format!("0x{:x}: {}", addr + (i * 16) as u64, hex.join(" ")));
            }
            Ok(out.join("\n"))
        }
        "freeze" => {
            let cg = dockdroid_power::AppCg::create("android").map_err(|e| e.to_string())?;
            cg.freeze().map_err(|e| e.to_string())?;
            Ok("frozen".into())
        }
        "thaw" => {
            let cg = dockdroid_power::AppCg::create("android").map_err(|e| e.to_string())?;
            cg.thaw().map_err(|e| e.to_string())?;
            Ok("thawed".into())
        }
        _ => Err(format!("tool tidak dikenal: {name}")),
    }
}
