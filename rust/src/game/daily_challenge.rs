//! Tägliche Herausforderung (5.14): jeden Tag derselbe Lauf für alle.
//!
//! Der Tag (Serverzeit, sonst Systemzeit) bestimmt Schwierigkeit und Startwert. Die Hindernisse kommen aus
//! diesem Startwert (`util::seed_spawn_rng`, nur im Hindernis-Code über `SeedScope`), deshalb sieht jeder
//! an einem Tag dieselbe Folge. Gespeichert wird in `stats.daily_challenge`:
//! `{date, best, attempts, streak, rewarded}`. Der erste beendete Lauf eines Tages bringt Bonus-Münzen,
//! die Serie zählt Tage am Stück, an denen mindestens ein Lauf beendet wurde.
use serde_json::json;

use super::core::*;
use super::save::DIFFICULTIES;
use super::state::{Snd, G};
use crate::pg::*;
use crate::util::*;

/// Mögliche Schwierigkeiten (Schwer doppelt: kommt am häufigsten)
pub const DAILY_DIFFS: [&str; 4] = ["Mittel", "Schwer", "Schwer", "Hardcore"];

pub fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() { h ^= b as u64; h = h.wrapping_mul(0x0000_0100_0000_01b3); }
    h
}

/// Schwierigkeit und Startwert eines Tages (`YYYY-MM-DD`)
pub fn spec_for(date: &str) -> (&'static str, u64) {
    let h = fnv1a(&format!("jnd-daily-{date}"));
    (DAILY_DIFFS[(h % DAILY_DIFFS.len() as u64) as usize], h)
}

/// Bonus für den ersten beendeten Lauf des Tages: 25 + Punkte/10 (höchstens 175) + 5 je Serientag (höchstens +50)
pub fn reward_for(score: i64, streak: i64) -> i64 { 25 + (score / 10).clamp(0, 175) + (streak.max(1) - 1).min(10) * 5 }

pub fn prev_day(date: &str) -> String {
    chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map(|d| (d - chrono::Duration::days(1)).format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}

/// Serie, wie sie heute angezeigt wird: läuft noch, wenn heute oder gestern gespielt wurde
pub fn shown_streak(dc: &Obj, today: &str) -> i64 {
    let d = dc.gs("date", "");
    if d == today || d == prev_day(today) { dc.gi("streak", 0) } else { 0 }
}

/// Ergebnis eines beendeten Laufs eintragen. Rückgabe: (Bonus-Münzen, neuer Tagesbestwert?)
pub fn record(dc: &mut Obj, date: &str, score: i64, give_reward: bool) -> (i64, bool) {
    let last = dc.gs("date", "");
    if last != date {
        let streak = if last == prev_day(date) { dc.gi("streak", 0) + 1 } else { 1 };
        dc.insert("date".into(), json!(date));
        dc.insert("best".into(), json!(0));
        dc.insert("attempts".into(), json!(0));
        dc.insert("rewarded".into(), json!(false));
        dc.insert("streak".into(), json!(streak));
    }
    dc.insert("attempts".into(), json!(dc.gi("attempts", 0) + 1));
    let old = dc.gi("best", 0);
    let new_best = score > old;
    if new_best { dc.insert("best".into(), json!(score)); }
    let mut bonus = 0;
    if give_reward && !dc.gb("rewarded", false) {
        bonus = reward_for(score, dc.gi("streak", 1));
        dc.insert("rewarded".into(), json!(true));
    }
    (bonus, new_best)
}

/// Was der Spieler nach einem Lauf sieht (Spielende-Karte)
#[derive(Clone, Debug, Default)]
pub struct DailyResult { pub best: i64, pub new_best: bool, pub bonus: i64, pub streak: i64 }

impl G {
    pub fn daily_today(&mut self) -> String { self.get_cached_current_date().0 }

    /// Herausforderung starten (vom Bildschirm „Tägliche Belohnung“ aus)
    pub fn start_daily_challenge(&mut self) {
        let date = self.daily_today();
        let (diff, _) = spec_for(&date);
        if !self.daily_challenge_active {
            self.daily_prev = Some((self.difficulty_index, self.current_game_mode.clone(), self.klassik_mode));
        }
        self.daily_challenge_active = true;
        self.daily_date = date;
        self.daily_result = None;
        self.difficulty_index = DIFFICULTIES.iter().position(|x| *x == diff).unwrap_or(1);
        self.current_game_mode = "standard".into();
        self.klassik_mode = false;
        self.play_sound(Snd::MenuClick);
        self.request_fade(Box::new(|g| {
            g.in_daily_rewards = false;
            g.game_running = true;
        }));
    }

    /// Zu Beginn jedes Laufs (auch bei „Nochmal“): Hindernis-Zufall auf den Tag setzen
    pub fn daily_round_start(&mut self) {
        if self.daily_challenge_active {
            let (_, seed) = spec_for(&self.daily_date.clone());
            seed_spawn_rng(Some(seed));
        } else {
            seed_spawn_rng(None);
        }
    }

    /// Lauf beendet: Ergebnis speichern, Bonus-Münzen zurückgeben
    pub fn finish_daily_run(&mut self, score: i64) -> i64 {
        let date = self.daily_date.clone();
        let mut dc = self.stats.gobj("daily_challenge");
        let (bonus, new_best) = record(&mut dc, &date, score, true);
        let res = DailyResult { best: dc.gi("best", 0), new_best, bonus, streak: dc.gi("streak", 1) };
        self.stats.insert("daily_challenge".into(), serde_json::Value::Object(dc));
        self.daily_result = Some(res);
        bonus
    }

    /// Zurück ins Menü: alte Auswahl wiederherstellen, normaler Zufall
    pub fn end_daily_challenge(&mut self) {
        seed_spawn_rng(None);
        if !self.daily_challenge_active { return; }
        self.daily_challenge_active = false;
        self.daily_result = None;
        if let Some((di, mode, kl)) = self.daily_prev.take() {
            self.difficulty_index = di;
            self.current_game_mode = mode;
            self.klassik_mode = kl;
        }
    }

    /// Karte „Tägliche Herausforderung“ auf dem Belohnungs-Bildschirm. Rückgabe: Rechteck des Start-Knopfs
    pub fn draw_daily_challenge_card(&mut self, bs: &Surface, r: Rect, hovered: bool) -> Rect {
        let today = self.daily_today();
        let (diff, _) = spec_for(&today);
        let dc = self.stats.gobj("daily_challenge");
        let played_today = dc.gs("date", "") == today;
        let best = if played_today { dc.gi("best", 0) } else { 0 };
        let attempts = if played_today { dc.gi("attempts", 0) } else { 0 };
        let streak = shown_streak(&dc, &today);
        let rewarded = played_today && dc.gb("rewarded", false);
        self.draw_panel(bs, r, 12, (110, 80, 210), 2);
        let mf = self.menu_font.clone();
        let sf = self.small_font.clone();
        let tc = self.get_text_color();
        bs.blit(&mf.render(&self.get_text("daily_challenge"), true, (175, 150, 255)), (r.x + 16, r.y + 12));
        let line1 = format!("{}: {}   ·   {}: {}", self.get_text("daily_challenge_today"), self.get_difficulty_name(diff),
            self.get_text("daily_challenge_streak"), streak);
        bs.blit(&sf.render(&line1, true, tc), (r.x + 16, r.y + 52));
        let line2 = if played_today {
            format!("{}: {}   ·   {}: {}", self.get_text("daily_challenge_best"), best, self.get_text("daily_challenge_attempts"), attempts)
        } else { self.get_text("daily_challenge_same_for_all") };
        bs.blit(&sf.render(&line2, true, tc), (r.x + 16, r.y + 76));
        let line3 = if rewarded { self.get_text("daily_challenge_rewarded") } else { self.get_text("daily_challenge_reward_hint") };
        bs.blit(&sf.render(&line3, true, if rewarded { (130, 130, 140) } else { GOLD_UI }), (r.x + 16, r.y + 100));
        let bw = 240.min(r.w / 2 - 20).max(170);
        let btn = Rect::new(r.right() - bw - 16, r.y + (r.h - 48) / 2, bw, 48);
        let label = if played_today { self.get_text("daily_challenge_again") } else { self.get_text("daily_challenge_play") };
        self.draw_ui_button(bs, btn, &label, BtnOpts { font: Some(sf.clone()), hovered, base_color: Some((110, 80, 210)), hover_color: Some((135, 105, 235)),
            text_color: Some((255, 255, 255)), border_color: Some((75, 50, 150)), hover_border_color: Some((210, 195, 255)), hover_border_width: Some(3), ..Default::default() });
        btn
    }
}

const GOLD_UI: (i32, i32, i32) = (230, 180, 40);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gleicher_tag_gleicher_lauf() {
        assert_eq!(spec_for("2026-12-19"), spec_for("2026-12-19"));
        let days: Vec<_> = (1..=28).map(|d| spec_for(&format!("2026-12-{d:02}")).1).collect();
        let mut u = days.clone(); u.sort(); u.dedup();
        assert_eq!(u.len(), days.len(), "jeder Tag hat einen eigenen Startwert");
        // alle möglichen Schwierigkeiten kommen im Dezember vor
        for d in ["Mittel", "Schwer", "Hardcore"] {
            assert!((1..=31).any(|n| spec_for(&format!("2026-12-{n:02}")).0 == d), "{d} fehlt");
        }
    }

    #[test]
    fn startwert_macht_hindernisse_gleich() {
        let run = |seed| {
            seed_spawn_rng(Some(seed));
            let _s = SeedScope::enter();
            let v: Vec<i64> = (0..50).map(|_| randint(0, 1000)).collect();
            drop(_s);
            seed_spawn_rng(None);
            v
        };
        let a = run(42);
        // Zufall außerhalb des Bereichs (Partikel …) darf die Folge nicht verschieben
        seed_spawn_rng(Some(42));
        let mut b = vec![];
        for _ in 0..50 { let _ = random(); let _s = SeedScope::enter(); b.push(randint(0, 1000)); }
        seed_spawn_rng(None);
        assert_eq!(a, b);
        assert_ne!(a, run(43));
        // ohne Startwert normaler Zufall
        let _s = SeedScope::enter();
        assert!(!spawn_rng_seeded());
    }

    #[test]
    fn serie_und_belohnung() {
        let mut dc = Obj::new();
        let (b1, nb1) = record(&mut dc, "2026-12-18", 300, true);
        assert_eq!((b1, nb1), (reward_for(300, 1), true));
        let (b2, nb2) = record(&mut dc, "2026-12-18", 200, true);
        assert_eq!((b2, nb2), (0, false), "nur der erste Lauf am Tag gibt Münzen");
        assert_eq!(dc.gi("best", 0), 300);
        assert_eq!(dc.gi("attempts", 0), 2);
        record(&mut dc, "2026-12-19", 50, true);
        assert_eq!(dc.gi("streak", 0), 2, "gestern gespielt → Serie läuft weiter");
        assert_eq!(dc.gi("best", 0), 50, "neuer Tag → neuer Bestwert");
        assert_eq!(shown_streak(&dc, "2026-12-20"), 2, "heute noch nicht gespielt, Serie lebt noch");
        assert_eq!(shown_streak(&dc, "2026-12-21"), 0, "einen Tag ausgelassen → Serie weg");
        record(&mut dc, "2026-12-22", 10, true);
        assert_eq!(dc.gi("streak", 0), 1);
        assert_eq!(reward_for(5000, 30), 25 + 175 + 50);
    }
}
