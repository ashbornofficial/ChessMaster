//! Length-delimited UTF-8 JSON across a small C ABI. Returned strings are Rust-owned.
use crate::session::Session;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    ffi::{c_char, CString},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex, OnceLock,
    },
};
const MAX_REQUEST: usize = 1024 * 1024;
static SESSIONS: OnceLock<Mutex<HashMap<u64, Arc<Session>>>> = OnceLock::new();
static NEXT_ID: AtomicU64 = AtomicU64::new(1);
fn registry() -> &'static Mutex<HashMap<u64, Arc<Session>>> {
    SESSIONS.get_or_init(|| Mutex::new(HashMap::new()))
}
pub fn request(value: Value) -> Result<Value, String> {
    let command = value
        .get("command")
        .and_then(Value::as_str)
        .ok_or("Missing command")?;
    match command {
        "configure_diagnostics" => {
            let directory = value
                .get("log_dir")
                .map(|v| v.as_str().ok_or("Expected log directory string"))
                .transpose()?;
            crate::diagnostics::configure(directory.map(std::path::Path::new))
                .map_err(|e| e.to_string())?;
            return Ok(crate::diagnostics::snapshot(false));
        }
        "diagnostics" => {
            crate::diagnostics::ensure();
            return Ok(crate::diagnostics::snapshot(
                value
                    .get("include_tail")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
            ));
        }
        "report_error" => {
            crate::diagnostics::ensure();
            let message = value
                .get("message")
                .and_then(Value::as_str)
                .ok_or("Expected diagnostic message")?;
            log::error!(target:"frontend","{message}");
            return Ok(json!({"recorded":true}));
        }
        "update_kind" => return Ok(json!({"kind":crate::updater::install_kind()})),
        "apply_update" => {
            crate::diagnostics::ensure();
            let path = value
                .get("path")
                .and_then(Value::as_str)
                .ok_or("Expected update path")?;
            let sha256 = value
                .get("sha256")
                .and_then(Value::as_str)
                .ok_or("Expected update checksum")?;
            crate::updater::apply(std::path::Path::new(path), sha256)?;
            return Ok(json!({"started":true}));
        }
        "open_release_page" => {
            let url = value
                .get("url")
                .and_then(Value::as_str)
                .ok_or("Expected release page url")?;
            crate::diagnostics::open_release_page(url)?;
            return Ok(json!({"opened":true}));
        }
        "hotkeys" => return Ok(crate::hotkeys::take()),
        "list_monitors" => {
            let monitors: Vec<Value> = crate::desktop::list_monitors()?
                .into_iter()
                .map(|m| {
                    json!({
                        "index": m.index,
                        "name": m.name,
                        "x": m.x,
                        "y": m.y,
                        "width": m.width,
                        "height": m.height,
                        "primary": m.primary,
                    })
                })
                .collect();
            return Ok(json!({"monitors": monitors}));
        }
        "load_prefs" => {
            return Ok(crate::prefs::load().to_json());
        }
        "archive_summary" => {
            return Ok(crate::archive::summary());
        }
        "inspect_syzygy" => {
            let path = value
                .get("path")
                .and_then(Value::as_str)
                .ok_or("Expected syzygy directory path")?;
            let status = crate::syzygy::inspect_folder(std::path::Path::new(path))?;
            return Ok(json!({
                "path": status.path,
                "rtbw_files": status.rtbw_files,
                "rtbz_files": status.rtbz_files,
                "max_pieces": status.max_pieces,
            }));
        }
        "list_books" => {
            let books: Vec<String> = crate::book::discover_books()
                .into_iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
            return Ok(json!({"books": books}));
        }
        "set_custom_hotkeys" => {
            let arr = value
                .get("combos")
                .and_then(Value::as_array)
                .filter(|a| a.len() == 3)
                .ok_or("Expected 3 hotkey combos [play, auto, stop]")?;
            for item in arr {
                let text = item.as_str().ok_or("Expected hotkey string")?;
                crate::hotkeys::parse_combo(text)?;
            }
            let mut prefs = crate::prefs::load();
            for (i, item) in arr.iter().enumerate() {
                prefs.custom_hotkeys[i] = item.as_str().unwrap().to_owned();
            }
            crate::prefs::save(&prefs)?;
            return Ok(json!({"saved": true, "custom_hotkeys": prefs.custom_hotkeys}));
        }
        "speak" => {
            let text = value
                .get("text")
                .and_then(Value::as_str)
                .ok_or("Expected speech text")?;
            crate::voice::speak(text);
            return Ok(json!({"spoken": true}));
        }
        "detect_motifs" => {
            let fen = value
                .get("fen")
                .and_then(Value::as_str)
                .ok_or("Expected FEN")?;
            let mv = value
                .get("move")
                .and_then(Value::as_str)
                .ok_or("Expected UCI move")?;
            let mate = value.get("mate").and_then(Value::as_i64).map(|m| m as i32);
            let findings = chesspilot_core::motifs::detect_motifs(fen, mv, mate);
            let list: Vec<Value> = findings
                .iter()
                .map(|f| json!({"motif": f.motif.label(), "detail": f.detail}))
                .collect();
            let note = chesspilot_core::coach_notes::explain_move(mv, None, None, None, &findings);
            return Ok(json!({"motifs": list, "note": note}));
        }
        "open_log_folder" => {
            crate::diagnostics::open_folder()?;
            return Ok(json!({"opened":true}));
        }
        _ => {}
    }
    if command == "open" {
        crate::diagnostics::ensure();
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let session = Arc::new(Session::default());
        let snapshot = session.snapshot();
        registry()
            .lock()
            .map_err(|_| "Session registry unavailable")?
            .insert(id, session);
        log::info!(target:"session","Opened session {id}");
        return Ok(json!({"session":id,"state":snapshot}));
    }
    let id = value
        .get("session")
        .and_then(Value::as_u64)
        .ok_or("Missing session ID")?;
    let session = registry()
        .lock()
        .map_err(|_| "Session registry unavailable")?
        .get(&id)
        .cloned()
        .ok_or("Session is closed or unknown")?;
    if command != "status" {
        log::debug!(target:"session","Session {id}: {command}");
    }
    match command {
        "status" => {}
        "configure" => session.configure(&value)?,
        "initialize_engine" => session.initialize_engine(&value)?,
        "initialize" => session.initialize(&value, true)?,
        "initialize_capture" => session.initialize_capture(&value)?,
        "initialize_human" => session.initialize_human(&value)?,
        "play" => session.play(&value)?,
        "set_auto" => {
            if value
                .get("enabled")
                .and_then(Value::as_bool)
                .ok_or("Expected enabled boolean")?
            {
                session.start_auto()?;
            } else {
                session.stop();
            }
        }
        "analyze" => session.analyze(
            value
                .get("fen")
                .and_then(Value::as_str)
                .ok_or("Missing FEN")?
                .into(),
        )?,
        "stop" => session.stop(),
        "set_coach" => {
            let enabled = value
                .get("enabled")
                .and_then(Value::as_bool)
                .ok_or("Expected enabled boolean")?;
            session.set_coach(enabled)?;
        }
        "export_pgn" => return Ok(session.export_pgn()),
        "save_prefs" => {
            session.save_prefs()?;
            return Ok(json!({"saved": true}));
        }
        "capture_lost" => session.capture_lost(
            value
                .get("reason")
                .and_then(Value::as_str)
                .unwrap_or("Capture permission lost"),
        ),
        "close" => {
            registry()
                .lock()
                .map_err(|_| "Session registry unavailable")?
                .remove(&id);
            session.close();
            log::info!(target:"session","Closed session {id}");
            crate::diagnostics::flush();
            return Ok(json!({"closed":true}));
        }
        _ => return Err("Unknown native command".into()),
    }
    Ok(json!({"session":id,"state":session.snapshot()}))
}

#[no_mangle]
pub extern "C" fn chesspilot_alloc(length: usize) -> *mut u8 {
    if length == 0 || length > MAX_REQUEST {
        return std::ptr::null_mut();
    }
    let mut bytes = Vec::new();
    if bytes.try_reserve_exact(length).is_err() {
        return std::ptr::null_mut();
    }
    bytes.resize(length, 0);
    Box::into_raw(bytes.into_boxed_slice()) as *mut u8
}
/// # Safety
/// `input` must address `length` initialized bytes, alive for the duration of this call.
#[no_mangle]
pub unsafe extern "C" fn chesspilot_request(input: *const u8, length: usize) -> *mut c_char {
    let response = std::panic::catch_unwind(|| {
        if input.is_null() || length == 0 || length > MAX_REQUEST {
            return json!({"ok":false,"error":"Invalid request buffer"});
        }
        let bytes = unsafe { std::slice::from_raw_parts(input, length) };
        let result = serde_json::from_slice(bytes)
            .map_err(|e| e.to_string())
            .and_then(request);
        match result {
            Ok(result) => json!({"ok":true,"result":result}),
            Err(error) => {
                log::error!(target:"ffi","Native request failed: {error}");
                json!({"ok":false,"error":error})
            }
        }
    })
    .unwrap_or_else(|_| json!({"ok":false,"error":"Native request panicked"}));
    CString::new(response.to_string())
        .expect("JSON escapes NUL")
        .into_raw()
}
/// # Safety
/// `input` must be a buffer returned by chesspilot_alloc with the same length, freed once.
#[no_mangle]
pub unsafe extern "C" fn chesspilot_free_input(input: *mut u8, length: usize) {
    if !input.is_null() {
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(input, length)) });
    }
}
/// # Safety
/// `response` must be a live pointer returned by chesspilot_request, freed exactly once.
#[no_mangle]
pub unsafe extern "C" fn chesspilot_free_response(response: *mut c_char) {
    if !response.is_null() {
        drop(unsafe { CString::from_raw(response) });
    }
}
