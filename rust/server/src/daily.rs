//! Tages-Rangliste der Täglichen Herausforderung (HTTP auf dem WebSocket-Port, wie die Replays):
//!
//! POST /daily/run?date=T&user=U&key=K&ghost=1   (Body: .jnr) - trägt ein, wenn besser; Antwort {"rank","total","best"}
//! GET  /daily/top?date=T&user=U                 - die besten 50 und der eigene Platz
//! GET  /daily/ghost?date=T&user=U               - Lauf ansehen bzw. als Geist
//!
//! Die Strecke eines Tages steht fest (`jnd_core::daily`), deshalb lässt sich ein Lauf grob prüfen: richtiges
//! Feld, richtige Schwierigkeit, vollständig bis zum letzten Leben und nicht mehr Punkte, als bis dahin
//! Hindernisse gekommen sind.
//!
//! Ablage: `<replays>/daily/<Tag>/board.json` und `<Name>.jnr`. Läufe nur von den besten 50 und nur wenige Tage.

use chrono::{Datelike, NaiveDate};
use crate::replays::{clean, file_safe, parse_head, ReplayStore};
use jnd_core::daily;
use jnd_core::net::ws::{HttpRequest, HttpResponse};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const TOP: usize = 50;
const MAX_PLAYERS: usize = 5000;
const KEEP_BOARD_DAYS: i64 = 35;
const KEEP_RUN_DAYS: i64 = 3;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Entry { name: String, score: i64, ticks: u64, ghost: bool, at: u64 }
type Board = BTreeMap<String, Entry>;

/// Tag als fortlaufende Zahl für `YYYY-MM-DD` (None = kein gültiges Datum)
pub fn day_number(date: &str) -> Option<i64> {
    let d = NaiveDate::parse_from_str(date, "%Y-%m-%d").ok()?;
    // nur die genaue Schreibweise (der Tag ist auch ein Ordnername)
    (d.format("%Y-%m-%d").to_string() == date).then(|| d.num_days_from_ce() as i64)
}

fn unix_now() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }
fn today() -> i64 { chrono::Utc::now().date_naive().num_days_from_ce() as i64 }

/// Prüft einen eingereichten Lauf. Ok = (Punkte, Logikschritte)
pub fn check_run(date: &str, body: &[u8]) -> Result<(i64, u64), &'static str> {
    let (diff, score) = parse_head(body).ok_or("kein Replay")?;
    let i16at = |p: usize| body.get(p..p + 2).map(|b| i16::from_le_bytes([b[0], b[1]]) as i32);
    if (i16at(4), i16at(6)) != (Some(daily::FIELD.0), Some(daily::FIELD.1)) { return Err("falsches Spielfeld"); }
    if diff != daily::spec_for(date).0 { return Err("falsche Schwierigkeit"); }
    let mut p = 12 + diff.len();
    let ticks = body.get(p + 8..p + 12).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]])).ok_or("unvollständig")?;
    p += 12;
    let mut last = 0;
    for _ in 0..ticks {
        let f = body.get(p..p + 11).ok_or("unvollständig")?;
        let s = i32::from_le_bytes([f[5], f[6], f[7], f[8]]) as i64;
        if s < last { return Err("Punkte passen nicht"); }
        last = s;
        p += 11 + f[10] as usize * 9;
    }
    // Der letzte Schritt (Treffer) ist nicht mehr aufgezeichnet, dort kann noch etwas dazukommen
    if p != body.len() || !(last..=last + 2).contains(&score) { return Err("Punkte passen nicht"); }
    if score > daily::max_score(date, ticks as u64 + 1) { return Err("Punkte nicht möglich"); }
    Ok((score, ticks as u64))
}

fn board_path(dir: &Path, date: &str) -> PathBuf { dir.join("daily").join(date).join("board.json") }
fn load(dir: &Path, date: &str) -> Board {
    std::fs::read_to_string(board_path(dir, date)).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
}
/// Beste zuerst; bei Gleichstand, wer es früher geschafft hat
fn ranked(b: &Board) -> Vec<(&String, &Entry)> {
    let mut v: Vec<_> = b.iter().collect();
    v.sort_by(|a, b| b.1.score.cmp(&a.1.score).then(a.1.at.cmp(&b.1.at)).then(a.0.cmp(b.0)));
    v
}
fn json_ok(v: serde_json::Value) -> HttpResponse { HttpResponse { status: 200, content_type: "application/json; charset=utf-8", body: v.to_string().into_bytes() } }

pub fn handle(st: &ReplayStore, dir: &Path, r: &HttpRequest) -> HttpResponse {
    let Some((date, day)) = r.param("date").and_then(|d| Some((d.to_string(), day_number(d)?))) else { return HttpResponse::text(400, "date fehlt"); };
    let user = r.param("user").and_then(|u| clean(u, 32));
    match (r.method.as_str(), r.path.trim_end_matches('/')) {
        ("GET", "/daily/top") => {
            let _g = st.lock.lock().unwrap();
            let b = load(dir, &date);
            let v = ranked(&b);
            let rank = user.and_then(|u| v.iter().position(|e| *e.0 == u)).map(|i| i + 1).unwrap_or(0);
            let list: Vec<_> = v.iter().take(TOP).map(|(_, e)| json!({"name": e.name, "score": e.score, "secs": e.ticks / 60, "ghost": e.ghost})).collect();
            json_ok(json!({"date": date, "total": v.len(), "rank": rank, "list": list}))
        }
        ("GET", "/daily/ghost") => {
            let Some(u) = user else { return HttpResponse::text(400, "user fehlt"); };
            match std::fs::read(dir.join("daily").join(&date).join(format!("{}.jnr", file_safe(&u)))) { Ok(b) => HttpResponse::bytes(b), Err(_) => HttpResponse::text(404, "kein Lauf") }
        }
        ("POST", "/daily/run") => {
            let (Some(u), Some(k)) = (user, r.param("key")) else { return HttpResponse::text(400, "user/key fehlt"); };
            // ein Tag Luft für Zeitzonen und Läufe über Mitternacht
            if (day - today()).abs() > 1 { return HttpResponse::text(400, "Tag ist vorbei"); }
            let (score, ticks) = match check_run(&date, &r.body) { Ok(x) => x, Err(e) => return HttpResponse::text(400, e) };
            let _g = st.lock.lock().unwrap();
            if let Err(e) = st.check_owner(dir, &u, k) { return e; }
            let first_today = !board_path(dir, &date).exists();
            let mut b = load(dir, &date);
            if b.len() >= MAX_PLAYERS && !b.contains_key(&u) { return HttpResponse::text(429, "Rangliste voll"); }
            let better = b.get(&u).map(|e| score > e.score).unwrap_or(true);
            if better {
                let ghost = r.param("ghost") != Some("0");
                let name = r.param("user").unwrap_or(&u).trim().to_string();
                b.insert(u.clone(), Entry { name, score, ticks, ghost, at: unix_now() });
                let dd = dir.join("daily").join(&date);
                let _ = std::fs::create_dir_all(&dd);
                let file = |u: &str| dd.join(format!("{}.jnr", file_safe(u)));
                let in_top = ranked(&b).iter().take(TOP).any(|e| *e.0 == u);
                if ghost && in_top { let _ = std::fs::write(file(&u), &r.body); } else { let _ = std::fs::remove_file(file(&u)); }
                // Läufe, die aus den besten 50 gefallen sind, brauchen keinen Platz mehr
                let out: Vec<String> = ranked(&b).iter().skip(TOP).filter(|e| e.1.ghost).map(|e| e.0.clone()).collect();
                for o in out { let _ = std::fs::remove_file(file(&o)); if let Some(e) = b.get_mut(&o) { e.ghost = false; } }
                let tmp = dd.join("board.json.tmp");
                let ok = std::fs::write(&tmp, serde_json::to_string(&b).unwrap_or_default()).and_then(|_| std::fs::rename(&tmp, board_path(dir, &date)));
                if ok.is_err() { return HttpResponse::text(500, "Speichern fehlgeschlagen"); }
            }
            if first_today { cleanup(dir, today()); }
            let v = ranked(&b);
            let rank = v.iter().position(|e| *e.0 == u).map(|i| i + 1).unwrap_or(0);
            json_ok(json!({"rank": rank, "total": v.len(), "best": b.get(&u).map(|e| e.score)}))
        }
        _ => HttpResponse::text(404, "nicht gefunden"),
    }
}

/// Alte Tage aufräumen: Läufe nach 3 Tagen, Ranglisten nach 35
fn cleanup(dir: &Path, today: i64) {
    let Ok(rd) = std::fs::read_dir(dir.join("daily")) else { return; };
    for e in rd.flatten() {
        let Some(day) = day_number(&e.file_name().to_string_lossy()) else { continue; };
        if today - day > KEEP_BOARD_DAYS { let _ = std::fs::remove_dir_all(e.path()); }
        else if today - day > KEEP_RUN_DAYS {
            for f in std::fs::read_dir(e.path()).into_iter().flatten().flatten() {
                if f.path().extension().map(|x| x == "jnr").unwrap_or(false) { let _ = std::fs::remove_file(f.path()); }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn datum() {
        assert_eq!(day_number("2028-02-29").map(|d| d + 1), day_number("2028-03-01"));
        for d in ["2026-02-29", "2026-13-01", "2026-1-01", "../../etc/x", "2026-12-32", "", "2026-12-2ü"] { assert_eq!(day_number(d), None, "{d}"); }
    }
    #[test]
    fn aufraeumen() {
        let dir = std::env::temp_dir().join(format!("jnd-daily-clean-{}", std::process::id()));
        for d in ["2026-12-21", "2026-12-15", "2026-10-01"] {
            std::fs::create_dir_all(dir.join("daily").join(d)).unwrap();
            for f in ["board.json", "a.jnr"] { std::fs::write(dir.join("daily").join(d).join(f), "{}").unwrap(); }
        }
        cleanup(&dir, day_number("2026-12-21").unwrap());
        let has = |p: &str| dir.join("daily").join(p).exists();
        assert!(has("2026-12-21/a.jnr") && has("2026-12-15/board.json"));
        assert!(!has("2026-12-15/a.jnr") && !has("2026-10-01"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
