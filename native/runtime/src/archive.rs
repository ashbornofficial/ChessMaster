//! Local JSONL game archive & weakness analytics (ACPL trend, opening win rates,
//! and Opening / Middlegame / Endgame accuracy). Zero SQLite dependency.

use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone)]
pub struct ArchiveEntry {
    pub date: String,
    pub result: String,
    pub eco: Option<String>,
    pub opening: Option<String>,
    pub acpl_white: Option<f64>,
    pub accuracy_white: Option<f64>,
    pub opening_acc: Option<f64>,
    pub middlegame_acc: Option<f64>,
    pub endgame_acc: Option<f64>,
    pub total_plies: usize,
}

impl ArchiveEntry {
    pub fn to_json(&self) -> Value {
        json!({
            "date": self.date,
            "result": self.result,
            "eco": self.eco,
            "opening": self.opening,
            "acpl_white": self.acpl_white,
            "accuracy_white": self.accuracy_white,
            "opening_acc": self.opening_acc,
            "middlegame_acc": self.middlegame_acc,
            "endgame_acc": self.endgame_acc,
            "total_plies": self.total_plies,
        })
    }
}

pub fn archive_path() -> Option<PathBuf> {
    crate::resources::user_data_directory()
        .ok()
        .map(|d| d.join("games.jsonl"))
}

pub fn append_to(path: &Path, entry: &ArchiveEntry) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    let line = serde_json::to_string(&entry.to_json()).map_err(|e| e.to_string())?;
    writeln!(file, "{line}").map_err(|e| e.to_string())
}

pub fn read_summary_from(path: &Path) -> Value {
    let Ok(text) = fs::read_to_string(path) else {
        return json!({
            "games": 0,
            "acpl_trend": [],
            "openings": [],
            "phase_accuracy": {"opening": null, "middlegame": null, "endgame": null}
        });
    };
    let mut games = 0usize;
    let mut acpl_trend = Vec::new();
    let mut openings: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let (mut op_sum, mut op_cnt) = (0.0f64, 0usize);
    let (mut mid_sum, mut mid_cnt) = (0.0f64, 0usize);
    let (mut end_sum, mut end_cnt) = (0.0f64, 0usize);

    for line in text
        .lines()
        .rev()
        .take(500)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
    {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        games += 1;
        if let Some(acpl) = v["acpl_white"].as_f64() {
            acpl_trend.push(acpl);
        }
        if let Some(name) = v["opening"].as_str() {
            let entry = openings.entry(name.to_owned()).or_insert((0, 0));
            entry.0 += 1;
            if v["result"].as_str() == Some("1-0") {
                entry.1 += 1;
            }
        }
        if let Some(a) = v["opening_acc"].as_f64() {
            op_sum += a;
            op_cnt += 1;
        }
        if let Some(a) = v["middlegame_acc"].as_f64() {
            mid_sum += a;
            mid_cnt += 1;
        }
        if let Some(a) = v["endgame_acc"].as_f64() {
            end_sum += a;
            end_cnt += 1;
        }
    }
    let opening_stats: Vec<Value> = openings
        .into_iter()
        .map(|(name, (played, wins))| {
            json!({
                "name": name,
                "played": played,
                "wins": wins,
                "win_rate": (wins as f64 * 100.0 / played.max(1) as f64),
            })
        })
        .collect();
    let avg = |sum: f64, cnt: usize| (cnt > 0).then(|| sum / cnt as f64);
    json!({
        "games": games,
        "acpl_trend": acpl_trend,
        "openings": opening_stats,
        "phase_accuracy": {
            "opening": avg(op_sum, op_cnt),
            "middlegame": avg(mid_sum, mid_cnt),
            "endgame": avg(end_sum, end_cnt),
        }
    })
}

pub fn append(entry: &ArchiveEntry) -> Result<(), String> {
    let path = archive_path().ok_or("No writable archive location")?;
    append_to(&path, entry)
}

pub fn summary() -> Value {
    archive_path()
        .map(|p| read_summary_from(&p))
        .unwrap_or_else(|| json!({"games": 0, "acpl_trend": [], "openings": []}))
}
