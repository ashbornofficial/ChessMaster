//! Session ownership behind the Flutter/native boundary. Heavy work stays off Dart's UI isolate.
#[cfg(any(
    windows,
    target_os = "linux",
    target_os = "macos",
    target_os = "android"
))]
use crate::controller::{MoveOutcome, Progress};
use crate::{
    controller::KnownPosition,
    desktop::CaptureBounds,
    engine::{Analysis, EngineService, Score, Timeouts},
    resources,
    vision::{BoardReader, OnnxPredictor},
};
use chesspilot_core::{
    config::{MoveMode, Settings, MAX_DEPTH, MIN_DEPTH},
    state::GameState,
    Color,
};
use serde_json::{json, Value};
use std::{
    path::PathBuf,
    process::Command,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
};
#[cfg(any(
    windows,
    target_os = "linux",
    target_os = "macos",
    target_os = "android"
))]
static DESKTOP_INPUT_OWNER: Mutex<()> = Mutex::new(());

struct State {
    settings: Settings,
    game: GameState,
    busy: bool,
    operation: Option<&'static str>,
    status: String,
    game_result: Option<&'static str>,
    engine_ready: bool,
    capture_ready: bool,
    analysis: Option<Analysis>,
    error: Option<String>,
    auto_mode: bool,
    /// Find the player's color from the board on the next Play or Auto.
    auto_color: bool,
    history_valid: bool,
    input_in_flight: bool,
    confirmed_source: Option<CaptureBounds>,
    download: Option<Value>,
    human: bool,
    rating: u32,
    human_ready: bool,
    human_missing: bool,
    human_path: Option<PathBuf>,
    /// Selected monitor index on multi-monitor Windows setups (`None` = primary monitor).
    monitor_index: Option<usize>,
    overlay_enabled: bool,
    adaptive_depth: bool,
    show_mini_board: bool,
    multipv: u32,
    blunder_threshold: i32,
    threat_radar: bool,
    voice_coach: bool,
    cloud_eval: bool,
    clipboard_watch: bool,
    capture_backend: String,
    syzygy_path: Option<String>,
    custom_hotkeys: [String; 3],
    coach_mode: bool,
    threat_move: Option<String>,
    coach_note: Option<String>,
    motifs: Vec<String>,
    lines: Vec<crate::engine::CandidateLine>,
    maia_candidates: Vec<(String, f32)>,
    game_record: chesspilot_core::pgn::GameRecord,
}
impl Default for State {
    fn default() -> Self {
        let prefs = crate::prefs::load();
        crate::voice::set_muted(!prefs.voice_coach);
        Self {
            settings: Settings::default(),
            game: GameState::default(),
            busy: false,
            operation: None,
            status: "Choose your color".into(),
            game_result: None,
            engine_ready: false,
            capture_ready: false,
            analysis: None,
            error: None,
            auto_mode: false,
            auto_color: false,
            history_valid: false,
            input_in_flight: false,
            confirmed_source: None,
            download: None,
            human: false,
            rating: crate::maia::DEFAULT_RATING,
            human_ready: false,
            human_missing: false,
            human_path: None,
            monitor_index: prefs.monitor_index,
            overlay_enabled: prefs.overlay_enabled,
            adaptive_depth: prefs.adaptive_depth,
            show_mini_board: prefs.show_mini_board,
            multipv: prefs.multipv,
            blunder_threshold: prefs.blunder_threshold,
            threat_radar: prefs.threat_radar,
            voice_coach: prefs.voice_coach,
            cloud_eval: prefs.cloud_eval,
            clipboard_watch: prefs.clipboard_watch,
            capture_backend: prefs.capture_backend,
            syzygy_path: prefs.syzygy_path,
            custom_hotkeys: prefs.custom_hotkeys,
            coach_mode: false,
            threat_move: None,
            coach_note: None,
            motifs: Vec::new(),
            lines: Vec::new(),
            maia_candidates: Vec::new(),
            game_record: chesspilot_core::pgn::GameRecord::default(),
        }
    }
}
pub struct Session {
    state: Mutex<State>,
    engine: Mutex<Option<EngineService>>,
    vision: Mutex<Option<BoardReader<OnnxPredictor>>>,
    maia: Mutex<Option<crate::maia::MaiaModel>>,
    overlay: Mutex<Option<crate::desktop::overlay_win::NativeOverlay>>,
    cancelled: AtomicBool,
    closed: AtomicBool,
    generation: AtomicU64,
    worker: Mutex<Option<JoinHandle<()>>>,
}
impl Default for Session {
    fn default() -> Self {
        Self {
            state: Mutex::new(State::default()),
            engine: Mutex::new(None),
            vision: Mutex::new(None),
            maia: Mutex::new(None),
            overlay: Mutex::new(None),
            cancelled: AtomicBool::new(false),
            closed: AtomicBool::new(false),
            generation: AtomicU64::new(0),
            worker: Mutex::new(None),
        }
    }
}
fn lock<T>(value: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    value.lock().unwrap_or_else(|e| e.into_inner())
}
fn score(value: Option<Score>) -> Value {
    match value {
        Some(Score::Centipawns(n)) => json!({"kind":"cp","value":n}),
        Some(Score::Mate(n)) => json!({"kind":"mate","value":n}),
        None => Value::Null,
    }
}
fn known_position(state: &State) -> Option<KnownPosition> {
    if !state.history_valid || state.game.last_fen.is_empty() {
        return None;
    }
    Some(KnownPosition {
        fen: state.game.last_fen.clone(),
        geometry: state.game.geometry?,
        source: state.confirmed_source?,
    })
}
fn sync_castling(state: &mut State) {
    if let Some(color) = state.game.color_indicator {
        if !state.game.last_fen.is_empty() {
            let rights = state.game.last_fen.split_whitespace().nth(2).unwrap_or("-");
            let (king, queen) = if color == Color::White {
                ('K', 'Q')
            } else {
                ('k', 'q')
            };
            // Confirmed FEN retains lost rights even if the king or rook returns home.
            state.settings.kingside &= rights.contains(king);
            state.settings.queenside &= rights.contains(queen);
        }
    }
}
#[cfg(any(
    windows,
    target_os = "linux",
    target_os = "macos",
    target_os = "android"
))]
fn confirm(state: &mut State, position: KnownPosition) -> Result<(), String> {
    state.game.update_last_fen_for_color(&position.fen)?;
    state.game.last_fen = position.fen;
    sync_castling(state);
    state.game.geometry = Some(position.geometry);
    state.confirmed_source = Some(position.source);
    state.history_valid = true;
    state.input_in_flight = false;
    Ok(())
}
#[cfg(any(
    windows,
    target_os = "linux",
    target_os = "macos",
    target_os = "android"
))]
fn played(state: &mut State, outcome: MoveOutcome) -> Result<(), String> {
    if let Some(position) = outcome.position() {
        let before_fen = state.game.last_fen.clone();
        confirm(state, position)?;
        let value = outcome.analysis.best_move.as_deref().unwrap_or("");
        state.status = if state.human {
            format!("Move Played: {value}")
        } else {
            format!("Best Move: {value}\nMove Played: {value}")
        };
        // A verified mate-in-one is checkmate; a negative mate score is still a future threat.
        if outcome.analysis.score == Some(Score::Mate(1)) {
            state.game_result = Some("checkmate");
            state.status = format!("Checkmate!\nMove played: {value}");
        }
        if !value.is_empty() {
            let (eval_cp, eval_mate) = match outcome.analysis.score {
                Some(Score::Centipawns(cp)) => (Some(cp), None),
                Some(Score::Mate(m)) => (None, Some(m)),
                None => (None, None),
            };
            let findings = chesspilot_core::motifs::detect_motifs(&before_fen, value, eval_mate);
            state.motifs = findings
                .iter()
                .map(|f| f.motif.label().to_owned())
                .collect();
            state.coach_note = Some(chesspilot_core::coach_notes::explain_move(
                value,
                Some(chesspilot_core::eval::MoveClass::Best),
                eval_cp,
                Some(0),
                &findings,
            ));
            if state.voice_coach {
                if let Some(note) = &state.coach_note {
                    crate::voice::speak(note);
                }
            }
            state.game_record.push(chesspilot_core::pgn::RecordedMove {
                ply: 0,
                uci: value.to_owned(),
                eval_cp,
                eval_mate,
                win_loss: Some(0.0),
                cp_loss: Some(0),
                classification: Some(chesspilot_core::eval::MoveClass::Best),
            });
        }
    } else {
        state.history_valid = false;
        let score = outcome
            .analysis
            .score
            .or_else(|| state.analysis.as_ref().and_then(|analysis| analysis.score));
        finish_game(state, score);
        let result_str = match state.game_result {
            Some("checkmate") => "1-0",
            Some("stalemate") => "1/2-1/2",
            _ => "*",
        };
        state.game_record.result = Some(result_str.into());
        let now = time::OffsetDateTime::now_utc();
        let date = format!(
            "{:04}.{:02}.{:02}",
            now.year(),
            u8::from(now.month()),
            now.day()
        );
        let (acc_w, _) = state.game_record.accuracy();
        let (acpl_w, _) = state.game_record.acpl();
        let _ = crate::archive::append(&crate::archive::ArchiveEntry {
            date,
            result: result_str.into(),
            eco: state.game_record.opening.map(|o| o.eco.to_owned()),
            opening: state.game_record.opening.map(|o| o.name.to_owned()),
            acpl_white: acpl_w,
            accuracy_white: acc_w,
            opening_acc: None,
            middlegame_acc: None,
            endgame_acc: None,
            total_plies: state.game_record.moves.len(),
        });
    }
    state.analysis = Some(outcome.analysis);
    Ok(())
}
fn finish_game(state: &mut State, score: Option<Score>) {
    state.game_result = state.game_result.or(Some(match score {
        Some(Score::Mate(0 | 1)) => "checkmate",
        Some(Score::Centipawns(_)) => "stalemate",
        _ => "game_over",
    }));
    state.auto_mode = false;
    state.status = match state.game_result {
        Some("checkmate") => "Checkmate!",
        Some("stalemate") => "Draw by stalemate",
        _ => "Game over",
    }
    .into();
}
#[cfg(any(
    windows,
    target_os = "linux",
    target_os = "macos",
    target_os = "android"
))]
fn move_failed(state: &mut State, error: &crate::controller::PlayError) {
    use crate::controller::PlayError;
    // EngineService restarts a failed process on the next request; this is not a setup failure.
    if state.input_in_flight
        || matches!(
            error,
            PlayError::GeometryChanged | PlayError::PositionChanged | PlayError::HistoryMismatch
        )
    {
        state.history_valid = false;
    }
}
impl Session {
    pub fn snapshot(&self) -> Value {
        let s = lock(&self.state);
        let (white_acc, black_acc) = s.game_record.accuracy();
        let accuracy = match (white_acc, black_acc) {
            (None, None) => Value::Null,
            (w, b) => json!({"white": w, "black": b}),
        };
        let opening = s
            .game_record
            .opening
            .map(|o| json!({"eco": o.eco, "name": o.name}))
            .unwrap_or(Value::Null);
        let lines: Vec<Value> = s
            .lines
            .iter()
            .map(|l| {
                json!({
                    "rank": l.rank,
                    "move": l.best_move,
                    "pv": l.pv,
                    "score": score(l.score),
                    "wdl": l.wdl,
                    "depth": l.depth,
                })
            })
            .collect();
        let maia_candidates: Vec<Value> = s
            .maia_candidates
            .iter()
            .map(|(mv, p)| json!({"move": mv, "prob": p}))
            .collect();
        let history: Vec<Value> = s
            .game_record
            .moves
            .iter()
            .map(|m| {
                json!({
                    "ply": m.ply,
                    "move": m.uci,
                    "eval_cp": m.eval_cp,
                    "eval_mate": m.eval_mate,
                    "class": m.classification.map(|c| c.as_str()),
                })
            })
            .collect();
        json!({"depth":s.settings.depth,"delay":s.settings.screenshot_delay,
            "mode":if s.settings.move_mode==MoveMode::Drag {"drag"} else {"click"},
            "kingside":s.settings.kingside,"queenside":s.settings.queenside,
            "color":s.game.color_indicator.map(Color::fen),"auto_color":s.auto_color,"busy":s.busy,"operation":s.operation,"status":s.status,
            "game_result":s.game_result,
            "engine_ready":s.engine_ready,"capture_ready":s.capture_ready,"automation_ready":s.capture_ready && crate::desktop::SUPPORTED,
            "confirmed_fen":if s.game.last_fen.is_empty(){None}else{Some(&s.game.last_fen)},
            "auto_mode":s.auto_mode,"coach_mode":s.coach_mode,"auto_available":s.game_result.is_none() && s.engine_ready && s.capture_ready && (s.game.color_indicator.is_some() || s.auto_color),
            "generation":self.generation.load(Ordering::Acquire),"error":s.error,
            "download":s.download,
            "engine":if s.human {"maia"} else {"stockfish"},"rating":s.rating,
            "monitor_index":s.monitor_index,
            "overlay_enabled":s.overlay_enabled,
            "adaptive_depth":s.adaptive_depth,
            "show_mini_board":s.show_mini_board,
            "multipv":s.multipv,
            "blunder_threshold":s.blunder_threshold,
            "threat_radar":s.threat_radar,
            "voice_coach":s.voice_coach,
            "cloud_eval":s.cloud_eval,
            "clipboard_watch":s.clipboard_watch,
            "capture_backend":s.capture_backend,
            "syzygy_path":s.syzygy_path,
            "custom_hotkeys":s.custom_hotkeys,
            "threat_move":s.threat_move,
            "coach_note":s.coach_note,
            "motifs":s.motifs,
            "opening":opening,
            "lines":lines,
            "maia_candidates":maia_candidates,
            "history":history,
            "accuracy":accuracy,
            "human":{"ready":s.human_ready,"missing":s.human_missing,"path":s.human_path.as_ref().map(|p|p.to_string_lossy()),
                "url":crate::maia::MODEL_URL,"sha256":crate::maia::MODEL_SHA256,"size":crate::maia::MODEL_SIZE},
            "analysis":s.analysis.as_ref().map(|a|json!({"best_move":a.best_move,"updated_fen":a.updated_fen,"depth":a.depth,"score":score(a.score),"stopped":a.stopped}))})
    }
    /// Maia's model takes roughly 100-200 MB; free it while Stockfish is selected. Switching
    /// back reloads it from disk in well under a second, with no download.
    fn unload_unused_maia(&self, state: &mut State) {
        if state.human {
            return;
        }
        // try_lock: a running move holds the model; the operation's end retries.
        if let Ok(mut model) = self.maia.try_lock() {
            if model.take().is_some() {
                log::info!(target:"maia", "Freed Maia while Stockfish is selected");
            }
            state.human_ready = false;
        }
    }
    pub fn configure(&self, args: &Value) -> Result<(), String> {
        let mut s = lock(&self.state);
        if self.closed.load(Ordering::Acquire) {
            return Err("Session is closed".into());
        }
        let mut settings = s.settings.clone();
        let mut color = s.game.color_indicator;
        let mut auto_color = s.auto_color;
        let mut human = s.human;
        let mut rating = s.rating;
        let mut monitor_index = s.monitor_index;
        if let Some(value) = args.get("monitor_index") {
            monitor_index = if value.is_null() {
                None
            } else {
                Some(
                    value
                        .as_u64()
                        .filter(|&n| n < 32)
                        .ok_or("Invalid monitor index")? as usize,
                )
            };
        }
        if let Some(value) = args.get("overlay_enabled").and_then(Value::as_bool) {
            s.overlay_enabled = value;
            if !value {
                if let Some(ov) = lock(&self.overlay).as_ref() {
                    ov.hide();
                }
            }
        }
        if let Some(value) = args.get("adaptive_depth").and_then(Value::as_bool) {
            s.adaptive_depth = value;
        }
        if let Some(value) = args.get("show_mini_board").and_then(Value::as_bool) {
            s.show_mini_board = value;
        }
        if let Some(value) = args.get("multipv").and_then(Value::as_u64) {
            s.multipv = value.clamp(1, 3) as u32;
        }
        if let Some(value) = args.get("blunder_threshold").and_then(Value::as_i64) {
            s.blunder_threshold = value.clamp(100, 600) as i32;
        }
        if let Some(value) = args.get("threat_radar").and_then(Value::as_bool) {
            s.threat_radar = value;
            if !value {
                s.threat_move = None;
            }
        }
        if let Some(value) = args.get("voice_coach").and_then(Value::as_bool) {
            s.voice_coach = value;
            crate::voice::set_muted(!value);
        }
        if let Some(value) = args.get("cloud_eval").and_then(Value::as_bool) {
            s.cloud_eval = value;
        }
        if let Some(value) = args.get("clipboard_watch").and_then(Value::as_bool) {
            s.clipboard_watch = value;
        }
        if let Some(value) = args.get("capture_backend").and_then(Value::as_str) {
            if matches!(value, "gdi" | "dxgi" | "wgc") {
                s.capture_backend = value.to_owned();
            }
        }
        if let Some(value) = args.get("syzygy_path") {
            s.syzygy_path = value.as_str().filter(|p| !p.is_empty()).map(str::to_owned);
        }
        if let Some(value) = args.get("engine") {
            human = match value.as_str() {
                Some("maia") => true,
                Some("stockfish") => false,
                _ => return Err("Expected stockfish or maia engine".into()),
            };
        }
        if let Some(value) = args.get("rating") {
            rating = value
                .as_u64()
                .filter(|n| {
                    (u64::from(crate::maia::MIN_RATING)..=u64::from(crate::maia::MAX_RATING))
                        .contains(n)
                        && n % 100 == 0
                })
                .ok_or("Rating must be 1000 to 2000 in steps of 100")? as u32;
        }
        if let Some(value) = args.get("depth") {
            settings.depth = value
                .as_u64()
                .filter(|n| (u64::from(MIN_DEPTH)..=u64::from(MAX_DEPTH)).contains(n))
                .ok_or_else(|| format!("Depth must be between {MIN_DEPTH} and {MAX_DEPTH}"))?
                as u32;
        }
        if let Some(value) = args.get("delay") {
            settings.screenshot_delay = value
                .as_f64()
                .filter(|n| n.is_finite() && (0.0..=1.0).contains(n))
                .ok_or("Delay must be between 0 and 1")?;
        }
        if let Some(value) = args.get("mode") {
            settings.move_mode = match value.as_str() {
                Some("drag") => MoveMode::Drag,
                Some("click") => MoveMode::Click,
                _ => return Err("Expected drag or click mode".into()),
            };
        }
        if let Some(value) = args.get("kingside") {
            settings.kingside = value.as_bool().ok_or("Expected kingside boolean")?;
        }
        if let Some(value) = args.get("queenside") {
            settings.queenside = value.as_bool().ok_or("Expected queenside boolean")?;
        }
        if let Some(value) = args.get("color") {
            // "auto" also starts over, so New game finds the color again.
            auto_color = value.as_str() == Some("auto");
            color = if value.is_null() || auto_color {
                None
            } else {
                Some(Color::parse(
                    value.as_str().ok_or("Expected color w, b or auto")?,
                )?)
            };
        }
        if color != s.game.color_indicator
            || auto_color != s.auto_color
            || settings != s.settings
            || human != s.human
            || rating != s.rating
            || monitor_index != s.monitor_index
        {
            s.auto_mode = false;
            if s.input_in_flight {
                s.history_valid = false;
            }
            // Startup services are independent of the selected side/settings.
            if !s
                .operation
                .is_some_and(|name| name.starts_with("initialize"))
            {
                self.generation.fetch_add(1, Ordering::AcqRel);
                self.cancel();
            }
            s.analysis = None;
        }
        if color != s.game.color_indicator || monitor_index != s.monitor_index {
            s.game_result = None;
            s.game.last_fen.clear();
            s.game.last_fen_by_color = [None, None];
            s.game.geometry = None;
            s.history_valid = false;
            s.confirmed_source = None;
            s.lines.clear();
            s.maia_candidates.clear();
            s.game_record.clear();
        }
        s.settings = settings;
        s.human = human;
        s.rating = rating;
        s.monitor_index = monitor_index;
        self.unload_unused_maia(&mut s);
        s.error = None;
        s.game.color_indicator = color;
        s.auto_color = auto_color;
        sync_castling(&mut s);
        s.game.move_mode = s.settings.move_mode;
        if !s.busy {
            s.status = match color {
                Some(Color::White) => "Playing as White",
                Some(Color::Black) => "Playing as Black",
                None if auto_color => "Your color is found from the board when you press Play",
                None => "Choose your color",
            }
            .into();
        }
        Ok(())
    }
    fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
        #[cfg(target_os = "android")]
        crate::android::bridge().cancel_pending();
    }
    pub fn stop(&self) {
        let mut s = lock(&self.state);
        self.cancel();
        self.generation.fetch_add(1, Ordering::AcqRel);
        s.auto_mode = false;
        s.coach_mode = false;
        if let Some(ov) = lock(&self.overlay).as_ref() {
            ov.hide();
        }
        if s.input_in_flight {
            s.history_valid = false;
        }
        s.status = if s.busy { "Stopping..." } else { "Stopped" }.into();
    }
    pub fn export_pgn(&self) -> Value {
        let s = lock(&self.state);
        let now = time::OffsetDateTime::now_utc();
        let date = format!(
            "{:04}.{:02}.{:02}",
            now.year(),
            u8::from(now.month()),
            now.day()
        );
        let (white, black) = match s.game.color_indicator {
            Some(Color::White) => ("Player", "Opponent"),
            Some(Color::Black) => ("Opponent", "Player"),
            None => ("White", "Black"),
        };
        let pgn = s.game_record.to_pgn(white, black, &date);
        let (wa, ba) = s.game_record.accuracy();
        let (w_acpl, b_acpl) = s.game_record.acpl();
        json!({
            "pgn": pgn,
            "opening": s.game_record.opening.map(|o| json!({"eco": o.eco, "name": o.name})),
            "accuracy": {"white": wa, "black": ba},
            "acpl": {"white": w_acpl, "black": b_acpl},
        })
    }
    pub fn save_prefs(&self) -> Result<(), String> {
        let s = lock(&self.state);
        let prefs = crate::prefs::Preferences {
            monitor_index: s.monitor_index,
            overlay_enabled: s.overlay_enabled,
            adaptive_depth: s.adaptive_depth,
            show_mini_board: s.show_mini_board,
            multipv: s.multipv,
            blunder_threshold: s.blunder_threshold,
            threat_radar: s.threat_radar,
            voice_coach: s.voice_coach,
            cloud_eval: s.cloud_eval,
            clipboard_watch: s.clipboard_watch,
            capture_backend: s.capture_backend.clone(),
            syzygy_path: s.syzygy_path.clone(),
            custom_hotkeys: s.custom_hotkeys.clone(),
        };
        drop(s);
        crate::prefs::save(&prefs)
    }
    /// Passive Coach / Hint mode: watches the board with ROI fast-skip, runs Multi-PV
    /// analysis, and draws click-through overlay arrows without touching mouse input.
    pub fn set_coach(self: &Arc<Self>, enabled: bool) -> Result<(), String> {
        if !enabled {
            self.stop();
            return Ok(());
        }
        #[cfg(not(any(
            windows,
            target_os = "linux",
            target_os = "macos",
            target_os = "android"
        )))]
        {
            Err("Coach mode is unavailable on this platform".into())
        }
        #[cfg(any(
            windows,
            target_os = "linux",
            target_os = "macos",
            target_os = "android"
        ))]
        {
            {
                let s = lock(&self.state);
                if !s.engine_ready || !s.capture_ready {
                    return Err("Initialize the engine and board capture first".into());
                }
            }
            self.launch("coach", move |session, id| {
                {
                    let mut s = lock(&session.state);
                    if session.generation.load(Ordering::Acquire) != id {
                        return Ok(());
                    }
                    s.coach_mode = true;
                    s.status = "Coach watching board (hint arrows only)...".into();
                }
                let mut roi_cache = crate::vision::RoiCache::default();
                let mut last_fen = String::new();
                while !session.cancelled.load(Ordering::Acquire) {
                    let (
                        depth,
                        multipv,
                        color_opt,
                        auto_color,
                        monitor_index,
                        overlay_enabled,
                        threat_radar,
                        voice_coach,
                    ) = {
                        let s = lock(&session.state);
                        if session.generation.load(Ordering::Acquire) != id {
                            break;
                        }
                        (
                            s.settings.depth,
                            s.multipv.max(3),
                            s.game.color_indicator,
                            s.auto_color,
                            s.monitor_index,
                            s.overlay_enabled,
                            s.threat_radar,
                            s.voice_coach,
                        )
                    };
                    let Ok((mut capture, _input)) = crate::desktop::open_for_monitor(monitor_index)
                    else {
                        std::thread::sleep(std::time::Duration::from_millis(400));
                        continue;
                    };
                    use crate::desktop::Capture as _;
                    let Ok(frame) = capture.capture() else {
                        std::thread::sleep(std::time::Duration::from_millis(400));
                        continue;
                    };
                    if roi_cache.is_unchanged(&frame.image) {
                        std::thread::sleep(std::time::Duration::from_millis(250));
                        continue;
                    }
                    let mut vision = lock(&session.vision);
                    let Some(reader) = vision.as_mut() else {
                        break;
                    };
                    let boxes = match reader.get_positions(&frame.image, true, &session.cancelled) {
                        Ok(Some(b)) => b,
                        _ => {
                            // Smart contrast/gamma recovery for dark or neon board themes.
                            let recovered = crate::vision::enhance::gamma_lift(&frame.image, 0.68)
                                .ok()
                                .and_then(|lifted| {
                                    reader
                                        .get_positions(&lifted, false, &session.cancelled)
                                        .ok()
                                        .flatten()
                                })
                                .or_else(|| {
                                    crate::vision::enhance::contrast_stretch(&frame.image)
                                        .ok()
                                        .and_then(|st| {
                                            reader
                                                .get_positions(&st, false, &session.cancelled)
                                                .ok()
                                                .flatten()
                                        })
                                });
                            match recovered {
                                Some(b) => b,
                                None => {
                                    roi_cache.invalidate();
                                    std::thread::sleep(std::time::Duration::from_millis(350));
                                    continue;
                                }
                            }
                        }
                    };
                    drop(vision);
                    let color = match (color_opt, auto_color) {
                        (Some(c), _) => c,
                        (None, true) => chesspilot_core::detection::bottom_color(&boxes)
                            .ok()
                            .flatten()
                            .unwrap_or(Color::White),
                        (None, false) => Color::White,
                    };
                    let Some(board) =
                        chesspilot_core::detection::get_fen_from_position(color, &boxes)
                            .ok()
                            .flatten()
                    else {
                        roi_cache.invalidate();
                        std::thread::sleep(std::time::Duration::from_millis(350));
                        continue;
                    };
                    roi_cache.update(&frame.image, board.geometry);
                    if board.fen == last_fen {
                        std::thread::sleep(std::time::Duration::from_millis(250));
                        continue;
                    }
                    last_fen = board.fen.clone();
                    let fen = chesspilot_core::fen::update_fen_castling_rights(
                        color, true, true, &board.fen,
                    )
                    .unwrap_or_else(|_| board.fen.clone());
                    let mut engine = lock(&session.engine);
                    let Some(eng) = engine.as_mut() else {
                        break;
                    };
                    let analyzed =
                        eng.get_best_lines(depth, multipv, &fen, &session.cancelled, |d, sc| {
                            let mut s = lock(&session.state);
                            if session.generation.load(Ordering::Acquire) == id {
                                s.status = format!("Coach analyzing... Depth {d}/{depth}");
                                s.analysis = Some(Analysis {
                                    best_move: None,
                                    updated_fen: None,
                                    depth: d,
                                    score: sc,
                                    stopped: false,
                                });
                            }
                        });
                    let threat = if threat_radar && !session.cancelled.load(Ordering::Acquire) {
                        crate::threat::detect_opponent_threat(eng, &fen, 8, &session.cancelled)
                    } else {
                        None
                    };
                    drop(engine);
                    if session.cancelled.load(Ordering::Acquire)
                        || session.generation.load(Ordering::Acquire) != id
                    {
                        break;
                    }
                    if let Ok((analysis, lines)) = analyzed {
                        let mut arrows: Vec<crate::desktop::overlay_win::OverlayArrow> = lines
                            .iter()
                            .take(3)
                            .enumerate()
                            .map(|(idx, line)| {
                                let rgba = match idx {
                                    0 => [76, 175, 80, 225],
                                    1 => [66, 165, 245, 165],
                                    _ => [171, 71, 188, 130],
                                };
                                crate::desktop::overlay_win::OverlayArrow {
                                    uci: line.best_move.clone(),
                                    color: rgba,
                                }
                            })
                            .collect();
                        if let Some(ref t) = threat {
                            arrows.push(crate::desktop::overlay_win::OverlayArrow {
                                uci: t.move_uci.clone(),
                                color: [239, 83, 80, 215],
                            });
                        }
                        let (note, motif_tags) = if let Some(ref mv) = analysis.best_move {
                            let mate = match analysis.score {
                                Some(Score::Mate(m)) => Some(m),
                                _ => None,
                            };
                            let cp = match analysis.score {
                                Some(Score::Centipawns(c)) => Some(c),
                                _ => None,
                            };
                            let findings = chesspilot_core::motifs::detect_motifs(&fen, mv, mate);
                            let tags: Vec<String> = findings
                                .iter()
                                .map(|f| f.motif.label().to_owned())
                                .collect();
                            let text = chesspilot_core::coach_notes::explain_move(
                                mv,
                                Some(chesspilot_core::eval::MoveClass::Best),
                                cp,
                                Some(0),
                                &findings,
                            );
                            if voice_coach {
                                crate::voice::speak(&text);
                            }
                            (Some(text), tags)
                        } else {
                            (None, Vec::new())
                        };
                        if overlay_enabled {
                            let mut ov = lock(&session.overlay);
                            if ov.is_none() {
                                *ov = crate::desktop::overlay_win::NativeOverlay::new().ok();
                            }
                            if let Some(overlay) = ov.as_ref() {
                                let _ = overlay.show(&crate::desktop::overlay_win::OverlayScene {
                                    origin_x: frame.bounds.x,
                                    origin_y: frame.bounds.y,
                                    width: frame.bounds.width,
                                    height: frame.bounds.height,
                                    geometry: board.geometry,
                                    orientation: color,
                                    arrows,
                                });
                            }
                        }
                        let mut s = lock(&session.state);
                        if session.generation.load(Ordering::Acquire) == id {
                            s.game.last_fen = fen;
                            s.game.geometry = Some(board.geometry);
                            s.confirmed_source = Some(frame.bounds);
                            s.threat_move = threat.map(|t| t.move_uci);
                            s.coach_note = note;
                            s.motifs = motif_tags;
                            s.status = analysis
                                .best_move
                                .as_deref()
                                .map(|m| format!("Coach hint: {m}"))
                                .unwrap_or_else(|| "Coach ready".into());
                            s.analysis = Some(analysis);
                            s.lines = lines;
                        }
                    }
                    std::thread::sleep(std::time::Duration::from_millis(250));
                }
                if let Some(ov) = lock(&session.overlay).as_ref() {
                    ov.hide();
                }
                lock(&session.state).coach_mode = false;
                Ok(())
            })
        }
    }
    pub fn capture_lost(&self, reason: &str) {
        log::warn!(target:"capture","Capture lost: {reason}");
        self.stop();
        let mut s = lock(&self.state);
        s.capture_ready = false;
        s.history_valid = false;
        s.status = "Capture stopped; reconnect to continue".into();
        s.error = Some(reason.chars().take(512).collect());
    }
    fn launch(
        self: &Arc<Self>,
        operation: &'static str,
        task: impl FnOnce(&Arc<Self>, u64) -> Result<(), String> + Send + 'static,
    ) -> Result<(), String> {
        let mut slot = lock(&self.worker);
        let id;
        {
            let mut state = lock(&self.state);
            if self.closed.load(Ordering::Acquire) {
                return Err("Session is closed".into());
            }
            if state.busy {
                return Err("A native operation is already running".into());
            }
            state.busy = true;
            state.auto_mode = operation == "auto";
            state.input_in_flight = false;
            state.operation = Some(operation);
            state.error = None;
            state.download = None;
            self.cancelled.store(false, Ordering::Release);
            id = self.generation.fetch_add(1, Ordering::AcqRel) + 1;
        }
        if let Some(old) = slot.take() {
            let _ = old.join();
        }
        let session = self.clone();
        log::info!(target:"session","Starting {operation} generation {id}");
        match thread::Builder::new()
            .name("chesspilot-session".into())
            .spawn(move || {
                let started=std::time::Instant::now();
                let result =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| task(&session, id)))
                        .unwrap_or_else(|_| Err("Native operation panicked".into()));
                let mut state = lock(&session.state);
                // A switch to Stockfish during this operation could not free Maia while
                // the operation held it; free it now.
                session.unload_unused_maia(&mut state);
                if session.generation.load(Ordering::Acquire) == id {
                    if let Err(error) = result {
                        log::error!(target:"session","{operation} generation {id} failed: {error}");
                        state.status = error.clone();
                        state.error = Some(error);
                    }
                } else {
                    state.status = "Stopped".into();
                }
                state.busy = false;
                log::info!(target:"session","{operation} generation {id} ended after {:?}: {}",started.elapsed(),state.status);
                state.auto_mode = false;
                if state.input_in_flight {
                    state.history_valid = false;
                    state.input_in_flight = false;
                }
                state.operation = None;
            }) {
            Ok(worker) => {
                *slot = Some(worker);
                Ok(())
            }
            Err(error) => {
                let mut state = lock(&self.state);
                state.busy = false;
                state.auto_mode = false;
                state.operation = None;
                Err(error.to_string())
            }
        }
    }
    pub fn initialize_engine(self: &Arc<Self>, args: &Value) -> Result<(), String> {
        self.initialize(args, false)
    }
    pub fn initialize(self: &Arc<Self>, args: &Value, with_capture: bool) -> Result<(), String> {
        let path = args
            .get("engine_path")
            .map(|v| v.as_str().map(PathBuf::from).ok_or("Expected engine path"))
            .transpose()?;
        let config = args
            .get("config_path")
            .map(|v| v.as_str().map(PathBuf::from).ok_or("Expected config path"))
            .transpose()?;
        let fallback = args
            .get("fallback_engine_path")
            .map(|v| {
                v.as_str()
                    .map(PathBuf::from)
                    .ok_or("Expected fallback engine path")
            })
            .transpose()?;
        let working_directory = args
            .get("engine_working_directory")
            .map(|v| {
                v.as_str()
                    .map(PathBuf::from)
                    .ok_or("Expected engine working directory")
            })
            .transpose()?;
        if working_directory.as_ref().is_some_and(|p| !p.is_absolute()) {
            return Err("Engine working directory must be absolute".into());
        }
        let args = args.clone();
        self.launch(
            if with_capture {
                "initialize"
            } else {
                "initialize_engine"
            },
            move |session, id| {
                let config = config
                    .map(Ok)
                    .unwrap_or_else(resources::default_config_path)
                    .map_err(|e| e.to_string())?;
                let options = resources::load_options(&config).map_err(|e| e.to_string())?;
                let path = match path {
                    Some(path) => path,
                    None => crate::installer::ensure_stockfish(&session.cancelled, |progress| {
                        let mut state = lock(&session.state);
                        if session.generation.load(Ordering::Acquire) == id {
                            state.status = progress["stage"]
                                .as_str()
                                .unwrap_or("Preparing engine")
                                .into();
                            state.download = Some(progress);
                        }
                    })?,
                };
                if session.cancelled.load(Ordering::Acquire) {
                    return Err("Engine setup cancelled".into());
                }
                {
                    let mut state = lock(&session.state);
                    if session.generation.load(Ordering::Acquire) != id {
                        return Ok(());
                    }
                    state.status = "Initializing Stockfish...".into();
                    state.engine_ready = false;
                }
                let old = lock(&session.engine).take();
                drop(old);
                let start = |path: &std::path::Path| -> Result<EngineService, String> {
                    let mut command=Command::new(path);
                    if let Some(directory)=&working_directory { command.current_dir(directory); }
                    let mut engine=EngineService::new(command,options.clone(),Timeouts::default()).map_err(|e|e.to_string())?;
                    engine.initialize(&session.cancelled).map_err(|e|e.to_string())?;
                    Ok(engine)
                };
                let engine=match start(&path) {
                    Ok(engine)=>engine,
                    Err(error)=> {
                        if session.cancelled.load(Ordering::Acquire) { return Err("Engine setup cancelled".into()); }
                        match fallback.filter(|p|p!=&path) {
                            Some(fallback)=> {
                                log::warn!(target:"setup","Optimized engine startup failed: {error}; trying {}",fallback.display());
                                start(&fallback).map_err(|e|format!("Engine startup failed: {error}; baseline fallback: {e}"))?
                            },
                            None=>return Err(error),
                        }
                    }
                };
                {
                    let mut state = lock(&session.state);
                    if session.generation.load(Ordering::Acquire) != id {
                        return Ok(());
                    }
                    *lock(&session.engine) = Some(engine);
                    state.engine_ready = true;
                    state.status = "Stockfish ready".into();
                    state.download = None;
                }
                if with_capture {
                    session.load_capture(id, &args)?;
                }
                Ok(())
            },
        )
    }
    fn load_capture(&self, id: u64, args: &Value) -> Result<(), String> {
        {
            let mut state = lock(&self.state);
            if self.generation.load(Ordering::Acquire) != id {
                return Ok(());
            }
            state.capture_ready = false;
            state.status = "Initializing board detection...".into();
        }
        *lock(&self.vision) = None;
        let path = |key| -> Result<Option<&str>, String> {
            args.get(key)
                .map(|v| v.as_str().ok_or_else(|| format!("Expected {key} string")))
                .transpose()
        };
        let (model, runtime) = resources::vision_paths(path("model_path")?, path("runtime_path")?)
            .map_err(|e| e.to_string())?;
        let reader = BoardReader::new(OnnxPredictor::load(&model, &runtime)?);
        #[cfg(any(
            windows,
            target_os = "linux",
            target_os = "macos",
            target_os = "android"
        ))]
        {
            use crate::desktop::Capture;
            let monitor_index = lock(&self.state).monitor_index;
            let (mut capture, _input) = crate::desktop::open_for_monitor(monitor_index)?;
            capture.capture()?;
        }
        if !crate::desktop::SUPPORTED {
            return Err("Native capture/input for this platform is not connected yet".into());
        }
        let mut state = lock(&self.state);
        if self.generation.load(Ordering::Acquire) != id {
            return Ok(());
        }
        *lock(&self.vision) = Some(reader);
        state.capture_ready = true;
        state.status = "Ready to play".into();
        Ok(())
    }
    pub fn initialize_capture(self: &Arc<Self>, args: &Value) -> Result<(), String> {
        let args = args.clone();
        self.launch("initialize_capture", move |session, id| {
            session.load_capture(id, &args)
        })
    }
    /// Load the Maia-2 model if it is present and verified; otherwise report that the app
    /// must download it to `human.path` (as `.part`) and call this again.
    pub fn initialize_human(self: &Arc<Self>, args: &Value) -> Result<(), String> {
        let text = |key: &str| -> Result<Option<String>, String> {
            args.get(key)
                .map(|v| {
                    v.as_str()
                        .map(str::to_owned)
                        .ok_or_else(|| format!("Expected {key} string"))
                })
                .transpose()
        };
        let model_path = text("model_path")?;
        let runtime_path = text("runtime_path")?;
        let folder = if cfg!(target_os = "android") {
            Some(
                PathBuf::from(
                    model_path
                        .as_deref()
                        .ok_or("Android needs its model folder")?,
                )
                .parent()
                .ok_or("Android model folder is missing")?
                .to_path_buf(),
            )
        } else {
            None
        };
        let path = crate::maia::model_path(folder.as_deref())?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Cannot create {}: {e}", parent.display()))?;
        }
        lock(&self.state).human_path = Some(path.clone());
        self.launch("initialize_human", move |session, id| {
            {
                let mut state = lock(&session.state);
                state.status = "Checking Maia model...".into();
                state.human_missing = false;
            }
            let present = crate::maia::install_downloaded(&path)?;
            if !present {
                let mut state = lock(&session.state);
                if session.generation.load(Ordering::Acquire) == id {
                    state.human_missing = true;
                    state.human_ready = false;
                    state.status = "Maia needs a one-time download".into();
                }
                return Ok(());
            }
            // Maia needs only ONNX Runtime, not the board-detection model; reuse the one
            // board detection already loaded.
            let runtime = match runtime_path
                .map(PathBuf::from)
                .or_else(crate::vision::onnx_runtime_in_use)
            {
                Some(path) => path,
                None => resources::onnx_runtime_path(None)
                    .map_err(|e| format!("ONNX Runtime for Maia: {e}"))?,
            };
            let model = crate::maia::MaiaModel::load(&path, &runtime)?;
            let mut state = lock(&session.state);
            if session.generation.load(Ordering::Acquire) != id {
                return Ok(());
            }
            *lock(&session.maia) = Some(model);
            state.human_ready = true;
            state.human_missing = false;
            state.status = "Maia ready".into();
            Ok(())
        })
    }
    pub fn play(self: &Arc<Self>, args: &Value) -> Result<(), String> {
        let target = args
            .get("return_target")
            .map(crate::desktop::return_target::ReturnTarget::parse)
            .transpose()?;
        if cfg!(target_os = "android") && target.is_some() {
            return Err("Android has no desktop pointer".into());
        }
        self.run_moves(false, target)
    }
    pub fn start_auto(self: &Arc<Self>) -> Result<(), String> {
        self.run_moves(true, None)
    }
    #[cfg(any(
        windows,
        target_os = "linux",
        target_os = "macos",
        target_os = "android"
    ))]
    fn progress(&self, id: u64, target_depth: u32, progress: Progress) -> Result<(), String> {
        let mut state = lock(&self.state);
        if self.generation.load(Ordering::Acquire) != id {
            return Ok(());
        }
        match progress {
            Progress::Status(status) => {
                log::debug!(target:"session", "Generation {id}: {status}");
                state.status = status.into();
            }
            Progress::Dispatching => {
                state.input_in_flight = true;
                state.status = "Playing move...".into();
            }
            Progress::Analysis(depth, score) => {
                // In Maia mode the depth belongs to Stockfish's quick check, not the choice.
                state.status = if state.human {
                    "Maia is choosing a move...".into()
                } else {
                    format!("Processing... Depth {depth}/{target_depth}")
                };
                state.analysis = Some(Analysis {
                    best_move: None,
                    updated_fen: None,
                    depth,
                    score,
                    stopped: false,
                });
            }
            Progress::Candidate(analysis) => state.analysis = Some(analysis),
            Progress::Observed(position) => confirm(&mut state, position)?,
            Progress::Played(outcome) => played(&mut state, outcome)?,
            Progress::Terminal => {
                state.history_valid = false;
                let score = state.analysis.as_ref().and_then(|analysis| analysis.score);
                finish_game(&mut state, score);
            }
        }
        Ok(())
    }
    fn run_moves(
        self: &Arc<Self>,
        automatic: bool,
        return_target: Option<crate::desktop::return_target::ReturnTarget>,
    ) -> Result<(), String> {
        #[cfg(not(any(
            windows,
            target_os = "linux",
            target_os = "macos",
            target_os = "android"
        )))]
        {
            let _ = (automatic, return_target);
            Err("Native capture/input for this platform is not connected yet".into())
        }
        #[cfg(any(
            windows,
            target_os = "linux",
            target_os = "macos",
            target_os = "android"
        ))]
        {
            {
                let state = lock(&self.state);
                if !state.engine_ready || !state.capture_ready {
                    return Err("Initialize the engine and board capture first".into());
                }
                if state.game_result.is_some() {
                    return Err("This game is over. Choose New game to play again".into());
                }
                if state.game.color_indicator.is_none() && !state.auto_color {
                    return Err("Choose your color first".into());
                }
                if state.human && !state.human_ready {
                    return Err(
                        "Maia isn't set up yet. Switch to Maia again to finish setup".into(),
                    );
                }
            }
            self.launch(
                if automatic { "auto" } else { "play" },
                move |session, id| {
                    let _owner =
                        match DESKTOP_INPUT_OWNER.try_lock() {
                            Ok(owner) => owner,
                            Err(std::sync::TryLockError::Poisoned(error)) => error.into_inner(),
                            Err(std::sync::TryLockError::WouldBlock) => return Err(
                                "Another session is controlling the desktop; wait for it to finish"
                                    .into(),
                            ),
                        };
                    use crate::controller::{self, Automation, Perception};
                    let (settings, color, auto_color, position, human, rating, monitor_index, blunder_loss) = {
                        let state = lock(&session.state);
                        if session.generation.load(Ordering::Acquire) != id {
                            return Ok(());
                        }
                        (
                            state.settings.clone(),
                            state.game.color_indicator,
                            state.auto_color,
                            known_position(&state),
                            state.human,
                            state.rating,
                            state.monitor_index,
                            state.blunder_threshold,
                        )
                    };
                    let mut vision = lock(&session.vision);
                    let (capture, mut input) = crate::desktop::open_for_monitor(monitor_index)?;
                    let mut source = Perception {
                        capture,
                        reader: vision.as_mut().ok_or("Board detector is unavailable")?,
                    };
                    // With Auto, every run looks again: a new game may have started
                    // without New game, with the player on the other side.
                    let (color, position) = match (color, auto_color) {
                        (Some(color), false) => (color, position),
                        (None, false) => return Err("Choose your color first".into()),
                        (current, true) => match session.find_color(id, &mut source, current)? {
                            Some(found) if Some(found) == current => (found, position),
                            Some(found) => (found, None),
                            None => return Ok(()),
                        },
                    };
                    let mut engine = lock(&session.engine);
                    let mut progress_error = None;
                    let check_depth = if cfg!(target_os = "android") { 10 } else { 12 };
                    let mut progress = |event| {
                        let target = if human { check_depth } else { settings.depth };
                        if let Err(error) = session.progress(id, target, event) {
                            progress_error = Some(error);
                            session.cancel();
                        }
                    };
                    let engine = engine.as_mut().ok_or("Engine is unavailable")?;
                    let mut maia = lock(&session.maia);
                    // Maia's top choices go to the log and snapshot for side-by-side comparison.
                    let mut report = |note: String| log::info!(target:"maia", "{note}");
                    let mut maia_picks: Vec<(String, f32)> = Vec::new();
                    let mut on_candidates = |picks: Vec<(String, f32)>| maia_picks = picks;
                    let mut human_player;
                    let mut engine = if human {
                        human_player = crate::human::HumanPlayer {
                            engine,
                            model: maia.as_mut().ok_or("Maia model is unavailable")?,
                            rating,
                            check_depth,
                            blunder_loss,
                            random: crate::maia::Random::from_clock(),
                            report: &mut report,
                            on_candidates: Some(&mut on_candidates),
                        };
                        crate::human::Player::Human(&mut human_player)
                    } else {
                        crate::human::Player::Stockfish(engine)
                    };
                    let engine = &mut engine;
                    let result = if automatic {
                        controller::auto_play(
                            &mut source,
                            &mut input,
                            engine,
                            controller::AutoRequest {
                                settings: &settings,
                                color,
                                position,
                            },
                            &session.cancelled,
                            &mut progress,
                        )
                        .map(|_| None)
                    } else {
                        controller::play_position(
                            &mut source,
                            &mut input,
                            engine,
                            controller::PlayRequest {
                                settings: &settings,
                                color,
                                known_position: position.as_ref(),
                            },
                            &session.cancelled,
                            &mut progress,
                        )
                        .map(Some)
                    };
                    if let (Ok(Some(outcome)),Some(target))=(&result,return_target) {
                        if outcome.confirmed_fen.is_some() && !session.cancelled.load(Ordering::Acquire) {
                            if let Err(error)=input.return_pointer(target,&session.cancelled) {
                                log::warn!(target:"input","Move verified; pointer return skipped: {error}");
                            }
                        }
                    }
                    let mut state = lock(&session.state);
                    if session.generation.load(Ordering::Acquire) != id {
                        return Ok(());
                    }
                    if !maia_picks.is_empty() {
                        state.maia_candidates = maia_picks;
                    }
                    if let Some(error) = progress_error {
                        return Err(error);
                    }
                    match result {
                        Ok(Some(outcome)) => played(&mut state, outcome),
                        Ok(None) => Ok(()),
                        // Not a failure: tell the user and keep the game history.
                        Err(error @ crate::controller::PlayError::OpponentToMove) => {
                            state.status = error.to_string();
                            Ok(())
                        }
                        Err(error) => {
                            move_failed(&mut state, &error);
                            Err(error.to_string())
                        }
                    }
                },
            )
        }
    }
    #[cfg(any(
        windows,
        target_os = "linux",
        target_os = "macos",
        target_os = "android"
    ))]
    /// Reads the board once and takes the side at the bottom as the player's color.
    /// `None` when this run was replaced meanwhile.
    /// An unclear board keeps a color already found; with none yet, it asks.
    fn find_color(
        &self,
        id: u64,
        source: &mut impl crate::controller::BoardSource,
        current: Option<Color>,
    ) -> Result<Option<Color>, String> {
        let raw = source.raw(&self.cancelled)?;
        let color = match (
            chesspilot_core::detection::bottom_color(&raw.boxes)?,
            current,
        ) {
            (Some(found), _) => found,
            (None, Some(current)) => return Ok(Some(current)),
            (None, None) => {
                return Err(
                    "Couldn't tell your color from the board. Choose White or Black instead".into(),
                )
            }
        };
        if Some(color) == current {
            return Ok(Some(color));
        }
        let mut state = lock(&self.state);
        if self.generation.load(Ordering::Acquire) != id {
            return Ok(None);
        }
        if current.is_some() {
            // The board turned around: a new game, so forget the old one.
            log::info!(target:"game", "The board now shows the other side; starting a new game");
            state.game_result = None;
            state.game.last_fen.clear();
            state.game.last_fen_by_color = [None, None];
            state.game.geometry = None;
            state.history_valid = false;
            state.confirmed_source = None;
            state.analysis = None;
        }
        state.game.color_indicator = Some(color);
        sync_castling(&mut state);
        state.status = format!(
            "Playing as {} (found from the board)",
            if color == Color::White {
                "White"
            } else {
                "Black"
            }
        );
        log::info!(target:"game", "Detected color {} from the board", color.fen());
        Ok(Some(color))
    }
    pub fn analyze(self: &Arc<Self>, fen: String) -> Result<(), String> {
        if !lock(&self.state).engine_ready {
            return Err("Initialize Stockfish first".into());
        }
        self.launch("analyze", move |session, id| {
            let depth = lock(&session.state).settings.depth;
            let result = lock(&session.engine)
                .as_mut()
                .ok_or("Engine is unavailable")?
                .get_best_move(depth, &fen, &session.cancelled, |depth, score_value| {
                    let mut state = lock(&session.state);
                    if session.generation.load(Ordering::Acquire) == id {
                        state.status = format!("Processing... Depth {depth}");
                        state.analysis = Some(Analysis {
                            best_move: None,
                            updated_fen: None,
                            score: score_value,
                            depth,
                            stopped: false,
                        });
                    }
                });
            match result {
                Ok(analysis) => {
                    let mut state = lock(&session.state);
                    if session.generation.load(Ordering::Acquire) != id {
                        return Ok(());
                    }
                    if let Some(mv) = &analysis.best_move {
                        state.status = format!("Best move found: {mv}");
                    } else {
                        finish_game(&mut state, analysis.score);
                    }
                    state.analysis = Some(analysis);
                    Ok(())
                }
                Err(error) => Err(error.to_string()),
            }
        })
    }
    pub fn close(&self) {
        if self.closed.swap(true, Ordering::AcqRel) {
            return;
        }
        self.stop();
        if let Some(worker) = lock(&self.worker).take() {
            let _ = worker.join();
        }
        *lock(&self.engine) = None;
        *lock(&self.vision) = None;
        *lock(&self.maia) = None;
        if let Some(ov) = lock(&self.overlay).take() {
            ov.hide();
        }
        let mut state = lock(&self.state);
        state.engine_ready = false;
        state.capture_ready = false;
    }
}

#[cfg(all(
    test,
    any(
        windows,
        target_os = "linux",
        target_os = "macos",
        target_os = "android"
    )
))]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};
    #[test]
    fn castling_checkboxes_follow_confirmed_rights_for_both_colors() {
        for (color, rights, king, queen) in [
            ("w", "Qkq", false, true),
            ("w", "Kkq", true, false),
            ("w", "kq", false, false),
            ("w", "KQq", true, true),
            ("b", "KQq", false, true),
            ("b", "KQk", true, false),
            ("b", "KQ", false, false),
            ("b", "Qkq", true, true),
        ] {
            let session = Session::default();
            session
                .configure(&json!({"color":color,"kingside":true,"queenside":true}))
                .unwrap();
            let position = KnownPosition {
                // Returning to the original squares must not restore lost rights.
                fen: format!("r3k2r/8/8/8/8/8/8/R3K2R w {rights} - 0 1"),
                geometry: chesspilot_core::board::BoardGeometry::new(0., 0., 80.).unwrap(),
                source: CaptureBounds {
                    x: 0,
                    y: 0,
                    width: 800,
                    height: 800,
                },
            };
            confirm(&mut lock(&session.state), position.clone()).unwrap();
            assert_eq!(session.snapshot()["kingside"], king, "{color} {rights}");
            assert_eq!(session.snapshot()["queenside"], queen, "{color} {rights}");
            session
                .configure(&json!({"kingside":true,"queenside":true}))
                .unwrap();
            assert_eq!(session.snapshot()["kingside"], king);
            assert_eq!(session.snapshot()["queenside"], queen);
            session
                .configure(&json!({"kingside":false,"queenside":false}))
                .unwrap();
            confirm(&mut lock(&session.state), position).unwrap();
            assert_eq!(session.snapshot()["kingside"], false);
            assert_eq!(session.snapshot()["queenside"], false);
            session.configure(&json!({"color":null})).unwrap();
            session
                .configure(&json!({"color":color,"kingside":true,"queenside":true}))
                .unwrap();
            assert_eq!(session.snapshot()["kingside"], true);
            assert_eq!(session.snapshot()["queenside"], true);
        }
    }
    #[test]
    fn game_results_preserve_readiness_and_only_reset_for_a_new_game() {
        for (score, confirmed, expected) in [
            (Some(Score::Mate(1)), true, Some("checkmate")),
            (Some(Score::Mate(-1)), true, None),
            (Some(Score::Mate(3)), true, None),
            (Some(Score::Mate(0)), false, Some("checkmate")),
            (Some(Score::Centipawns(0)), false, Some("stalemate")),
            (None, false, Some("game_over")),
            (None, false, Some("stalemate")),
        ] {
            let session = Arc::new(Session::default());
            session.configure(&json!({"color":"w"})).unwrap();
            {
                let mut state = lock(&session.state);
                state.engine_ready = true;
                state.capture_ready = true;
                if score.is_none() && expected == Some("stalemate") {
                    state.analysis = Some(Analysis {
                        best_move: Some("b6a6".into()),
                        updated_fen: None,
                        score: Some(Score::Centipawns(0)),
                        depth: 10,
                        stopped: false,
                    });
                }
                played(
                    &mut state,
                    MoveOutcome {
                        analysis: Analysis {
                            best_move: confirmed.then(|| "b6b7".into()),
                            updated_fen: None,
                            score,
                            depth: 10,
                            stopped: false,
                        },
                        confirmed_fen: confirmed.then(|| "k7/1Q6/2K5/8/8/8/8/8 b - - 1 1".into()),
                        geometry: chesspilot_core::board::BoardGeometry::new(0., 0., 80.).unwrap(),
                        source: CaptureBounds {
                            x: 0,
                            y: 0,
                            width: 800,
                            height: 800,
                        },
                    },
                )
                .unwrap();
            }
            assert_eq!(session.snapshot()["game_result"], json!(expected));
            assert_eq!(session.snapshot()["error"], Value::Null);
            if expected.is_some() {
                assert!(session.play(&json!({})).unwrap_err().contains("New game"));
                assert_eq!(session.snapshot()["busy"], false);
                assert_eq!(session.snapshot()["auto_available"], false);
                session
                    .progress(
                        session.generation.load(Ordering::Acquire),
                        10,
                        Progress::Terminal,
                    )
                    .unwrap();
                assert_eq!(session.snapshot()["game_result"], json!(expected));
                session.configure(&json!({"depth":16})).unwrap();
                assert_eq!(session.snapshot()["game_result"], json!(expected));
            }
            session.configure(&json!({"color":null})).unwrap();
            assert_eq!(session.snapshot()["game_result"], Value::Null);
            assert_eq!(session.snapshot()["confirmed_fen"], Value::Null);
            assert_eq!(session.snapshot()["engine_ready"], true);
            assert_eq!(session.snapshot()["capture_ready"], true);
        }
    }
    #[test]
    fn a_position_error_does_not_turn_a_ready_engine_into_a_setup_failure() {
        let mut state = State {
            engine_ready: true,
            capture_ready: true,
            ..State::default()
        };
        move_failed(
            &mut state,
            &crate::controller::PlayError::Engine(
                "Unsupported position. King can be captured".into(),
            ),
        );
        assert!(state.engine_ready);
        assert!(state.capture_ready);
        assert!(state.game_result.is_none());
    }
    #[test]
    fn a_rejected_baseline_is_discarded_so_the_next_play_can_resynchronize() {
        use crate::controller::PlayError;
        for error in [
            PlayError::PositionChanged,
            PlayError::HistoryMismatch,
            PlayError::GeometryChanged,
        ] {
            let mut state = State::default();
            let position = KnownPosition {
                fen: "4k3/8/8/8/4P3/8/8/4K3 b - e3 0 1".into(),
                geometry: chesspilot_core::board::BoardGeometry::new(0., 0., 80.).unwrap(),
                source: CaptureBounds {
                    x: 0,
                    y: 0,
                    width: 800,
                    height: 800,
                },
            };
            confirm(&mut state, position.clone()).unwrap();
            assert!(known_position(&state).is_some());
            move_failed(&mut state, &error);
            assert!(known_position(&state).is_none(), "{error}");
            assert_eq!(state.game.last_fen, position.fen);
            confirm(&mut state, position).unwrap();
            assert!(known_position(&state).is_some());
        }
    }
    #[test]
    fn auto_is_available_before_the_first_manual_move_when_services_and_color_are_ready() {
        let session = Session::default();
        assert_eq!(session.snapshot()["auto_available"], false);
        {
            let mut state = lock(&session.state);
            state.engine_ready = true;
            state.capture_ready = true;
        }
        assert_eq!(session.snapshot()["auto_available"], false);
        session.configure(&json!({"color":"w"})).unwrap();
        assert_eq!(session.snapshot()["auto_available"], true);
        assert_eq!(session.snapshot()["confirmed_fen"], Value::Null);
        session.configure(&json!({"color":null})).unwrap();
        assert_eq!(session.snapshot()["auto_available"], false);
    }
    #[test]
    fn auto_color_waits_for_the_board_and_starts_over_on_new_game() {
        let session = Session::default();
        {
            let mut state = lock(&session.state);
            state.engine_ready = true;
            state.capture_ready = true;
        }
        session.configure(&json!({"color":"auto"})).unwrap();
        let snapshot = session.snapshot();
        assert_eq!(snapshot["auto_color"], true);
        assert_eq!(snapshot["color"], Value::Null);
        assert_eq!(snapshot["auto_available"], true);
        // A detected color is kept until New game, which asks the board again.
        lock(&session.state).game.color_indicator = Some(Color::Black);
        lock(&session.state).game.last_fen = "8/8/8/8/8/8/8/k6K b - - 0 1".into();
        session.configure(&json!({"color":"auto"})).unwrap();
        let snapshot = session.snapshot();
        assert_eq!(snapshot["color"], Value::Null);
        assert_eq!(snapshot["confirmed_fen"], Value::Null);
        assert_eq!(snapshot["auto_color"], true);
        session.configure(&json!({"color":"w"})).unwrap();
        assert_eq!(session.snapshot()["auto_color"], false);
        session.configure(&json!({"color":null})).unwrap();
        assert_eq!(session.snapshot()["auto_available"], false);
        assert!(session.configure(&json!({"color":"x"})).is_err());
    }
    #[test]
    fn capture_loss_stops_work_and_invalidates_auto_history() {
        let session = Session::default();
        {
            let mut s = lock(&session.state);
            s.engine_ready = true;
            s.capture_ready = true;
            s.auto_mode = true;
            s.history_valid = true;
            s.busy = true;
            s.input_in_flight = true;
        }
        session.capture_lost("Display rotated");
        let snapshot = session.snapshot();
        assert_eq!(snapshot["engine_ready"], true);
        assert_eq!(snapshot["capture_ready"], false);
        assert_eq!(snapshot["auto_mode"], false);
        assert_eq!(snapshot["auto_available"], false);
        assert_eq!(snapshot["error"], "Display rotated");
        assert!(!lock(&session.state).history_valid);
        assert!(session.cancelled.load(Ordering::Acquire));
    }
    #[test]
    fn stop_preserves_waiting_history_but_invalidates_uncertain_input_and_ignores_late_events() {
        for dispatched in [false, true] {
            let session = Session::default();
            let position = KnownPosition {
                fen: "4k3/8/8/8/4P3/8/8/4K3 b - e3 0 1".into(),
                geometry: chesspilot_core::board::BoardGeometry::new(0., 0., 80.).unwrap(),
                source: CaptureBounds {
                    x: 0,
                    y: 0,
                    width: 800,
                    height: 800,
                },
            };
            {
                let mut state = lock(&session.state);
                state.engine_ready = true;
                state.capture_ready = true;
                state.game.color_indicator = Some(Color::White);
                confirm(&mut state, position.clone()).unwrap();
                state.auto_mode = true;
            }
            assert_eq!(session.snapshot()["auto_available"], true);
            if dispatched {
                session.progress(0, 15, Progress::Dispatching).unwrap();
            }
            session.stop();
            assert_eq!(session.snapshot()["auto_mode"], false);
            assert_eq!(session.snapshot()["auto_available"], true);
            assert_eq!(lock(&session.state).history_valid, !dispatched);
            session
                .progress(
                    0,
                    15,
                    Progress::Observed(KnownPosition {
                        fen: "4k3/8/8/8/4P3/8/8/4K3 w - - 0 2".into(),
                        ..position.clone()
                    }),
                )
                .unwrap();
            assert_eq!(session.snapshot()["confirmed_fen"], position.fen);
        }
    }
    #[test]
    fn another_session_cannot_start_desktop_work_while_a_move_owns_input() {
        let owner = lock(&DESKTOP_INPUT_OWNER);
        let session = Arc::new(Session::default());
        {
            let mut state = lock(&session.state);
            state.engine_ready = true;
            state.capture_ready = true;
            state.game.color_indicator = Some(Color::White);
        }
        session.play(&json!({})).unwrap();
        let deadline = Instant::now() + Duration::from_secs(2);
        while session.snapshot()["busy"] == true {
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(5));
        }
        assert!(session.snapshot()["error"]
            .as_str()
            .unwrap()
            .contains("Another session"));
        drop(owner);
        session.close();
    }
}
