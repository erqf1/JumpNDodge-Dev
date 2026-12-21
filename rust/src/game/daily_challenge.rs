//! Tägliche Herausforderung (5.14): jeden Tag derselbe Lauf für alle.
//!
//! Der Tag (Netzzeit, sonst Systemzeit) bestimmt Schwierigkeit und Strecke (`jnd_core::daily`). Gespielt wird
//! auf einem festen Feld von 800x600 (`G::fixed_field`, im Fenster vergrößert), ohne Powers und ohne Mods.
//! Die Läufe zählen nicht für die normalen Highscores, weil man die Strecke auswendig lernen kann.
//!
//! Gespeichert wird nur zusätzlich in `stats.daily_challenge` (ältere Versionen ignorieren das Feld):
//! `{date, best, attempts, rewarded, streak, streak_date, best_streak, history: {Tag: Bestwert}}`.
//! Serie und Bonus zählen ab `MIN_SCORE` Punkten, den Bonus gibt es einmal am Tag und nur mit Internet
//! (wie die tägliche Belohnung).
use serde_json::{json, Value};

use super::core::*;
use super::daily_net::BoardState;
use super::replay::Recording;
use super::save::DIFFICULTIES;
use super::state::{Snd, G};
use crate::pg::*;
use crate::util::*;
use jnd_core::daily::{spec_for, MIN_SCORE};

/// So viele Tage bleiben im Verlauf
const HISTORY_DAYS: usize = 14;

/// Farbe der Herausforderung (Titel, Hervorhebungen), auf hellem und dunklem Grund lesbar
pub fn daily_color(dark: bool) -> (i32, i32, i32) { if dark { (178, 156, 255) } else { (98, 68, 196) } }
pub fn muted_color(dark: bool) -> (i32, i32, i32) { if dark { (150, 148, 172) } else { (104, 102, 128) } }

/// Bonus für den ersten gezählten Lauf des Tages: 25 + Punkte/10 (höchstens 175) + 5 je Serientag (höchstens +50)
pub fn reward_for(score: i64, streak: i64) -> i64 { 25 + (score / 10).clamp(0, 175) + (streak.max(1) - 1).min(10) * 5 }

fn shift_day(date: &str, days: i64) -> String {
    chrono::NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map(|d| (d + chrono::Duration::days(days)).format("%Y-%m-%d").to_string())
        .unwrap_or_default()
}
pub fn prev_day(date: &str) -> String { shift_day(date, -1) }

/// Serie, wie sie heute angezeigt wird: läuft noch, wenn heute oder gestern ein Lauf gezählt hat
pub fn shown_streak(dc: &Obj, today: &str) -> i64 {
    let d = dc.gs("streak_date", "");
    if d == today || d == prev_day(today) || d == shift_day(today, 1) { dc.gi("streak", 0) } else { 0 }
}

/// Bestwerte der letzten 7 Tage, ältester zuerst (None = nicht gespielt)
pub fn week(dc: &Obj, today: &str) -> Vec<Option<i64>> {
    let h = dc.gobj("history");
    (0..7).rev().map(|i| h.gv(&shift_day(today, -i)).and_then(as_i)).collect()
}

/// Was der Spieler nach einem Lauf sieht (Spielende-Karte)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DailyResult {
    pub date: String,
    pub best: i64,
    pub new_best: bool,
    pub bonus: i64,
    pub streak: i64,
    /// Lauf zählt für Serie und Bonus (mindestens MIN_SCORE Punkte)
    pub counted: bool,
    /// Bonus wäre fällig gewesen, aber ohne Internet gibt es keinen
    pub offline: bool,
}

/// Ergebnis eines beendeten Laufs eintragen. `online` = Datum kommt aus dem Netz (nur dann gibt es Coins)
pub fn record(dc: &mut Obj, date: &str, score: i64, online: bool) -> DailyResult {
    if dc.gs("date", "") != date {
        dc.insert("date".into(), json!(date));
        dc.insert("best".into(), json!(0));
        dc.insert("attempts".into(), json!(0));
        dc.insert("rewarded".into(), json!(false));
    }
    dc.insert("attempts".into(), json!(dc.gi("attempts", 0) + 1));
    let old = dc.gi("best", 0);
    let new_best = score > old;
    if new_best { dc.insert("best".into(), json!(score)); }
    let mut h = dc.gobj("history");
    h.insert(date.into(), json!(old.max(score)));
    let mut days: Vec<String> = h.keys().cloned().collect();
    days.sort();
    for d in days.iter().take(days.len().saturating_sub(HISTORY_DAYS)) { h.shift_remove(d); }
    dc.insert("history".into(), Value::Object(h));
    let counted = score >= MIN_SCORE;
    let last = dc.gs("streak_date", "");
    // Uhr einen Tag zurück (Zeitzone, offline): Serie unverändert lassen
    if counted && last != date && last != shift_day(date, 1) {
        let streak = if last == prev_day(date) { dc.gi("streak", 0) + 1 } else { 1 };
        dc.insert("streak".into(), json!(streak));
        dc.insert("streak_date".into(), json!(date));
        dc.insert("best_streak".into(), json!(dc.gi("best_streak", 0).max(streak)));
    }
    let due = counted && !dc.gb("rewarded", false);
    let mut bonus = 0;
    if due && online {
        bonus = reward_for(score, dc.gi("streak", 1));
        dc.insert("rewarded".into(), json!(true));
    }
    DailyResult { date: date.into(), best: old.max(score), new_best, bonus, streak: shown_streak(dc, date), counted, offline: due && !online }
}

/// Lage der Karte und ihrer Knöpfe (Zeichnen und Klicks nutzen dieselben Werte)
#[derive(Clone, Copy, Debug)]
pub struct CardLayout { pub card: Rect, pub play: Rect, pub board: Rect, pub text_w: i32 }

pub fn card_layout(w: i32) -> CardLayout {
    let card = Rect::new(66, 134, w - 132, 150);
    if card.w >= 460 {
        let bw = (card.w / 3).clamp(190, 240);
        let play = Rect::new(card.right() - bw - 16, card.y + 22, bw, 48);
        let board = Rect::new(play.x, play.bottom() + 14, bw, 42);
        CardLayout { card, play, board, text_w: play.x - card.x - 32 }
    } else {
        // schmales Fenster: Knöpfe nebeneinander unter dem Text, alles etwas höher (dafür ohne Coin-Anzeige)
        let card = Rect::new(card.x, card.y - 48, card.w, 178);
        let bw = (card.w - 42) / 2;
        let play = Rect::new(card.x + 16, card.bottom() - 56, bw, 40);
        let board = Rect::new(play.right() + 10, play.y, bw, 40);
        CardLayout { card, play, board, text_w: card.w - 32 }
    }
}

impl G {
    pub fn daily_today(&mut self) -> String {
        if let Some(d) = &self.daily_date_override { return d.clone(); }
        self.get_cached_current_date().0
    }

    /// Herausforderung starten (vom Bildschirm „Tägliche Belohnung“ aus)
    pub fn start_daily_challenge(&mut self) {
        self.play_sound(Snd::MenuClick);
        self.request_fade(Box::new(|g| g.begin_daily_challenge()));
    }

    /// Umschalten auf die Herausforderung. Die alte Auswahl kommt mit `end_daily_challenge` zurück; in den
    /// Einstellungen steht sie die ganze Zeit unverändert, auch wenn das Fenster mitten im Lauf zugeht.
    pub fn begin_daily_challenge(&mut self) {
        if !self.daily_challenge_active {
            self.daily_prev = Some((self.difficulty_index, self.current_game_mode.clone(), self.klassik_mode));
        }
        self.daily_challenge_active = true;
        self.daily_result = None;
        self.in_daily_rewards = false;
        self.in_menu = false;
        self.game_running = true;
    }

    /// Zu Beginn jedes Laufs (auch bei „Neustart“): Tag und Schwierigkeit festlegen. Läuft ein Lauf über
    /// Mitternacht, zählt er für den Tag, an dem er begonnen hat; erst der nächste gehört zum neuen Tag.
    pub fn daily_round_start(&mut self) -> Option<jnd_core::daily::Course> {
        self.fixed_field = None;
        if !self.daily_challenge_active { return None; }
        let date = self.daily_today();
        let (diff, _) = spec_for(&date);
        self.daily_result = None;
        self.difficulty_index = DIFFICULTIES.iter().position(|x| *x == diff).unwrap_or(1);
        self.current_game_mode = "standard".into();
        self.klassik_mode = false;
        self.fixed_field = Some(jnd_core::daily::FIELD);
        self.sync_window_size();
        let c = jnd_core::daily::Course::new(&date);
        self.daily_date = date;
        Some(c)
    }

    /// Zurück im Menü: alte Auswahl wiederherstellen (die Hauptschleife ruft das auf, sobald keine Runde mehr läuft)
    pub fn end_daily_challenge(&mut self) {
        self.fixed_field = None;
        if !self.daily_challenge_active { return; }
        self.daily_challenge_active = false;
        self.daily_result = None;
        if let Some((di, mode, kl)) = self.daily_prev.take() {
            self.difficulty_index = di;
            self.current_game_mode = mode;
            self.klassik_mode = kl;
        }
    }

    /// Lauf der Herausforderung beendet: Tageswerte, Coins, Gesamtstatistik. Keine normalen Highscores.
    pub fn end_round_daily(&mut self, score: i64, difficulty: &str, round_duration: f64) {
        let date = self.daily_date.clone();
        let online = self.get_cached_current_date().1;
        let mut dc = self.stats.gobj("daily_challenge");
        let old_best = if dc.gs("date", "") == date { dc.gi("best", 0) } else { 0 };
        let res = record(&mut dc, &date, score, online);
        self.stats.insert("daily_challenge".into(), Value::Object(dc));
        let gained = self.compute_coins(score, difficulty, round_duration) + res.bonus;
        let s = &mut self.stats;
        for (k, add) in [("total_rounds", 1), ("coins", gained), ("total_deaths", 1), ("total_coins_earned", gained)] {
            let v = s.gi(k, 0) + add;
            s.insert(k.into(), json!(v));
        }
        let ttp = s.gf("total_time_played", 0.0) + round_duration;
        s.insert("total_time_played".into(), jf(ttp));
        self.save_section("stats", None);
        println!("[Herausforderung] {} {} Punkte {} (Bestwert {}, Serie {}, Bonus {})", date, difficulty, score, res.best, res.streak, res.bonus);
        if let Some(mut r) = self._last_recording.take() {
            r.score = score;
            self.save_recording(&r, false);
            if res.new_best { self.save_daily_recording(&date, &r); self.submit_daily_run(&date, &r); }
        }
        self.check_achievements(&super::achievements::Round { score, seconds: round_duration as i64, ..self._ach_round });
        self.daily_result = Some(res.clone());
        self.fixed_field = None;
        self.stop_music();
        self.show_game_over(score, gained, old_best, res.new_best, round_duration as i64);
    }

    // ---------------- Bestlauf des Tages (Geist und Replay) ----------------
    /// `data/replays/daily-<Tag>.jnr`; ältere Tage werden dabei gelöscht
    fn save_daily_recording(&self, date: &str, rec: &Recording) {
        let dir = self.replay_dir();
        let _ = std::fs::create_dir_all(&dir);
        let keep = [format!("daily-{}.jnr", date), format!("daily-{}.jnr", prev_day(date))];
        if let Ok(rd) = std::fs::read_dir(&dir) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if n.starts_with("daily-") && n.ends_with(".jnr") && !keep.contains(&n) { let _ = std::fs::remove_file(e.path()); }
            }
        }
        let _ = std::fs::write(dir.join(&keep[0]), rec.encode());
    }
    pub fn load_daily_recording(&self, date: &str) -> Option<Recording> {
        Recording::decode(&std::fs::read(self.replay_dir().join(format!("daily-{}.jnr", date))).ok()?)
    }

    // ---------------- Karte auf dem Belohnungs-Bildschirm ----------------
    pub fn draw_daily_challenge_card(&mut self, bs: &Surface, l: CardLayout, play_hot: bool, board_hot: bool) {
        let today = self.daily_today();
        let (diff, _) = spec_for(&today);
        let dc = self.stats.gobj("daily_challenge");
        let played = dc.gs("date", "") == today;
        let dark = self.is_dark_mode();
        let r = l.card;
        self.draw_panel(bs, r, 12, (110, 80, 210), 2);
        let mf = self.menu_font.clone();
        let sf = self.small_font.clone();
        let (tc, vc, mc) = (self.get_text_color(), daily_color(dark), muted_color(dark));
        let x = r.x + 16;
        bs.blit(&mf.render_fit(&self.get_text("daily_challenge"), l.text_w, vc), (x, r.y + 12));
        let line1 = format!("{}: {}   ·   {}: {}", self.get_text("daily_challenge_today"), self.get_difficulty_name(diff),
            self.get_text("daily_challenge_streak"), shown_streak(&dc, &today));
        bs.blit(&sf.render_fit(&line1, l.text_w, tc), (x, r.y + 48));
        let line2 = if played {
            format!("{}: {}   ·   {}: {}", self.get_text("daily_challenge_best"), dc.gi("best", 0), self.get_text("daily_challenge_attempts"), dc.gi("attempts", 0))
        } else { self.get_text("daily_challenge_same_for_all") };
        bs.blit(&sf.render_fit(&line2, l.text_w, tc), (x, r.y + 70));
        let rank = self.daily_board_state(&today).and_then(|b| match b { BoardState::Ready(b) => b.rank.map(|r| (r, b.total)), _ => None });
        let line3 = if let Some((n, total)) = rank { py_format(&self.get_text("daily_challenge_rank"), &[&n.to_string(), &total.to_string()]) }
            else if played && dc.gb("rewarded", false) { self.get_text("daily_challenge_rewarded") }
            else { py_format(&self.get_text("daily_challenge_reward_hint"), &[&MIN_SCORE.to_string()]) };
        bs.blit(&sf.render_fit(&line3, l.text_w, if rank.is_some() { vc } else { mc }), (x, r.y + 92));
        // letzte 7 Tage als Blöcke: gefüllt = gezählter Lauf, halb = gespielt, Rahmen = heute
        if r.w >= 460 {
            let empty = if dark { (58, 56, 80) } else { (206, 204, 226) };
            for (i, v) in week(&dc, &today).into_iter().enumerate() {
                let b = Rect::new(x + i as i32 * 22, r.y + 120, 16, 14);
                match v {
                    Some(p) if p >= MIN_SCORE => { draw::rect(bs, vc, b, 0, 0); }
                    Some(_) => { draw::rect(bs, empty, b, 0, 0); draw::rect(bs, vc, Rect::new(b.x, b.y + 7, 16, 7), 0, 0); }
                    None => { draw::rect(bs, empty, b, 0, 0); }
                }
                if i == 6 { draw::rect(bs, tc, b.inflate(6, 6), 2, 0); }
            }
        }
        let label = self.get_text(if played { "daily_challenge_again" } else { "daily_challenge_play" });
        self.draw_ui_button(bs, l.play, &label, BtnOpts { font: Some(sf.clone()), hovered: play_hot, base_color: Some((110, 80, 210)), hover_color: Some((135, 105, 235)),
            text_color: Some((255, 255, 255)), border_color: Some((75, 50, 150)), hover_border_color: Some((210, 195, 255)), hover_border_width: Some(3), ..Default::default() });
        self.draw_ui_button(bs, l.board, &self.get_text("daily_board"), BtnOpts { font: Some(sf), hovered: board_hot, ..Default::default() });
    }

    /// Zeilen der Herausforderung auf der Spielende-Karte (statt Highscore), y = Mitte der Karte
    pub fn draw_daily_result(&mut self, bs: &Surface, cx: i32, y: i32, dr: &DailyResult, coins: i64) {
        self.poll_daily_net();
        let dark = self.is_dark_mode();
        let (vc, mc) = (daily_color(dark), muted_color(dark));
        let mf = self.menu_font.clone();
        let sf = self.small_font.clone();
        let mid = |s: Surface, y: i32| bs.blit(&s, (cx - s.get_width() / 2, y));
        let t = if dr.new_best { format!("{}: {}", self.get_text("daily_challenge_new_best"), dr.best) } else { format!("{}: {}", self.get_text("daily_challenge_best"), dr.best) };
        mid(mf.render_fit(&t, 440, vc), y - 56);
        let mut t = format!("+{} {}", coins, self.get_text("coins"));
        if dr.bonus > 0 { t = format!("{}  ({} +{})", t, self.get_text("daily_challenge_bonus"), dr.bonus); }
        mid(sf.render_fit(&t, 440, if dark { GOLD } else { (128, 98, 0) }), y - 20);
        let t = if !dr.counted { py_format(&self.get_text("daily_challenge_too_few"), &[&MIN_SCORE.to_string()]) }
            else if dr.offline { self.get_text("daily_challenge_offline") }
            else { format!("{}: {}", self.get_text("daily_challenge_streak"), dr.streak) };
        mid(sf.render_fit(&t, 440, mc), y + 4);
        let rank = match self.daily_board_state(&dr.date) { Some(BoardState::Ready(b)) => b.rank.map(|r| (r, b.total)), _ => None };
        if let Some((n, total)) = rank {
            mid(sf.render_fit(&py_format(&self.get_text("daily_challenge_rank"), &[&n.to_string(), &total.to_string()]), 440, vc), y + 28);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serie_und_belohnung() {
        let mut dc = Obj::new();
        let r = record(&mut dc, "2026-12-18", 300, true);
        assert_eq!((r.bonus, r.new_best, r.streak, r.counted), (reward_for(300, 1), true, 1, true));
        let r = record(&mut dc, "2026-12-18", 200, true);
        assert_eq!((r.bonus, r.new_best, r.best), (0, false, 300), "nur der erste gezählte Lauf am Tag gibt Coins");
        assert_eq!(dc.gi("attempts", 0), 2);
        record(&mut dc, "2026-12-19", 50, true);
        assert_eq!(dc.gi("streak", 0), 2, "gestern gespielt, Serie läuft weiter");
        assert_eq!(dc.gi("best", 0), 50, "neuer Tag, neuer Bestwert");
        assert_eq!(shown_streak(&dc, "2026-12-20"), 2, "heute noch nicht gespielt, Serie lebt noch");
        assert_eq!(shown_streak(&dc, "2026-12-21"), 0, "einen Tag ausgelassen, Serie weg");
        record(&mut dc, "2026-12-22", 10, true);
        assert_eq!(dc.gi("streak", 0), 1);
        assert_eq!(dc.gi("best_streak", 0), 2);
        assert_eq!(reward_for(5000, 30), 25 + 175 + 50);
    }

    #[test]
    fn zu_wenig_punkte_zaehlen_nicht() {
        let mut dc = Obj::new();
        let r = record(&mut dc, "2026-12-18", 0, true);
        assert_eq!((r.bonus, r.streak, r.counted, r.new_best), (0, 0, false, false));
        let r = record(&mut dc, "2026-12-18", MIN_SCORE - 1, true);
        assert_eq!((r.bonus, r.counted, r.new_best), (0, false, true), "Bestwert zählt trotzdem");
        let r = record(&mut dc, "2026-12-18", MIN_SCORE, true);
        assert!(r.bonus > 0 && r.streak == 1, "der Bonus ist danach noch zu holen");
        assert_eq!(dc.gi("attempts", 0), 3);
    }

    #[test]
    fn ohne_internet_kein_bonus_aber_serie() {
        let mut dc = Obj::new();
        let r = record(&mut dc, "2026-12-18", 40, false);
        assert_eq!((r.bonus, r.offline, r.streak), (0, true, 1));
        let r = record(&mut dc, "2026-12-18", 20, true);
        assert_eq!((r.bonus, r.offline), (reward_for(20, 1), false), "später am Tag online: Bonus wird nachgeholt");
    }

    #[test]
    fn uhr_springt() {
        let mut dc = Obj::new();
        record(&mut dc, "2026-12-18", 40, true);
        record(&mut dc, "2026-12-19", 40, true);
        // Zeitzone/offline: einen Tag zurück ändert die Serie nicht und macht sie danach nicht kaputt
        let r = record(&mut dc, "2026-12-18", 40, false);
        assert_eq!(r.streak, 2);
        assert_eq!(record(&mut dc, "2026-12-20", 40, true).streak, 3);
        // völlig falsche Uhr (weit in der Zukunft) sperrt niemanden aus
        record(&mut dc, "2031-01-01", 40, false);
        assert_eq!(record(&mut dc, "2026-12-21", 40, true).streak, 1);
    }

    #[test]
    fn verlauf_der_woche() {
        let mut dc = Obj::new();
        for (d, p) in [("2026-12-01", 5), ("2026-12-15", 12), ("2026-12-17", 3), ("2026-12-21", 80)] { record(&mut dc, d, p, true); }
        assert_eq!(week(&dc, "2026-12-21"), vec![Some(12), None, Some(3), None, None, None, Some(80)]);
        for d in 1..=20 { record(&mut dc, &format!("2027-01-{d:02}"), 11, true); }
        assert_eq!(dc.gobj("history").len(), HISTORY_DAYS);
        assert_eq!(week(&dc, "2027-01-20"), vec![Some(11); 7]);
    }

    /// Der Spielstand von 5.13.1 bleibt, wie er ist: Es kommt nur ein Feld dazu, vorhandene ändern sich nicht.
    #[test]
    fn spielstand_nur_ergaenzt() {
        let mut stats = obj_of(crate::data::d("default_stats"));
        stats.insert("coins".into(), json!(1234));
        let before = stats.clone();
        let mut dc = stats.gobj("daily_challenge");
        record(&mut dc, "2026-12-21", 50, true);
        stats.insert("daily_challenge".into(), Value::Object(dc));
        for (k, v) in &before { assert_eq!(stats.get(k), Some(v), "{k}"); }
        assert_eq!(stats.len(), before.len() + 1);
    }

    #[test]
    fn karte_ueberlappt_nicht() {
        for w in [400, 533, 600, 640, 800, 1280, 2560] {
            let l = card_layout(w);
            for b in [l.play, l.board] {
                assert!(b.left() >= l.card.left() && b.right() <= l.card.right() && b.bottom() <= l.card.bottom(), "{w}: {b:?} ragt aus {:?}", l.card);
            }
            assert!(!l.play.colliderect(&l.board), "{w}");
            assert!(l.text_w >= 200, "{w}: nur {} px Text", l.text_w);
        }
    }
}
