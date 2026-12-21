//! Erfolge: Bedingungen, Freischalten, Bildschirm.
//!
//! Fast alles lässt sich aus dem Spielstand ablesen (`progress`), deshalb zählen auch Runden von
//! früher, als die Erfolge noch abgeschaltet waren. Nur was in keiner Statistik steht (ohne Treffer,
//! mehrere 1-UPs in einer Runde, Phoenix) kommt aus der gerade beendeten Runde (`Round`).
//! Mod-Runden und der Custom-Modus zählen nicht.
//! Freigeschaltete stehen wie immer als `{code: true}` im Abschnitt `achievements`.

use super::core::*;
use super::daily_challenge::{daily_color, muted_color};
use super::state::{Snd, G};
use crate::data::d;
use crate::pg::*;
use crate::util::*;
use serde_json::{json, Value};

/// Gruppen (Text-Schlüssel) mit ihren Erfolgen, in der Reihenfolge der Anzeige
pub const CATS: [(&str, &[&str]); 7] = [
    ("ach_cat_daily", &["daily_first", "daily_streak_3", "daily_streak_7", "daily_streak_30"]),
    ("ach_cat_score", &["score_10", "score_50", "score_100", "score_200", "score_300", "score_500", "score_1000"]),
    ("ach_cat_rounds", &["first_round", "five_rounds", "ten_rounds", "twenty_rounds", "fifty_rounds", "hundred_rounds"]),
    ("ach_cat_diff", &["dynamic_start", "speed_demon", "hardcore_start", "hardcore_survivor", "impossible_start", "impossible_survivor",
        "nightmare_start", "nightmare_survivor", "hell_start", "hell_survivor"]),
    ("ach_cat_pickups", &["pickup_1up", "pickup_3x_1up", "pickup_10x_1up", "pickup_5_in_run"]),
    ("ach_cat_coins", &["coins_100", "coins_500", "coins_1000", "coins_2500"]),
    ("ach_cat_special", &["survive_60s", "no_damage_run", "phoenix_revived"]),
];
const POPUP_SECS: f64 = 3.5;
const HEAD_H: i32 = 30;
const ROW_H: i32 = 52;
/// Sichtbarer Bereich des Bildschirms: oben / Abstand unten
const TOP: i32 = 104;
const BOTTOM: i32 = 66;

/// Eckdaten der gerade beendeten Runde (Standard = keine Runde, nur den Spielstand prüfen)
#[derive(Clone, Copy, Default, Debug)]
pub struct Round {
    pub score: i64,
    pub seconds: i64,
    pub hits: i32,
    /// Punkte beim ersten Treffer
    pub clean_score: i64,
    pub oneups: i64,
    pub phoenix: bool,
}

#[derive(Clone)]
pub struct AchPopup { pub title: String, pub coins: i64, pub start_time: f64 }

pub fn all_codes() -> impl Iterator<Item = &'static str> { CATS.iter().flat_map(|(_, c)| c.iter().copied()) }
pub fn ach_coins(code: &str) -> i64 { d("achievement_defs").gv(code).and_then(|v| v.as_array()).and_then(|a| as_i(&a[1])).unwrap_or(0) }

fn best_of(o: &Obj) -> i64 { o.iter().filter(|(k, _)| *k != "Custom").filter_map(|(_, v)| as_i(v)).max().unwrap_or(0) }

/// Stand und Ziel eines Erfolgs. Freigeschaltet ist er ab Stand >= Ziel.
pub fn progress(code: &str, stats: &Obj, scores: &Obj, times: &Obj, r: &Round) -> (i64, i64) {
    let rounds = stats.gi("total_rounds", 0);
    let played = |diff: &str| (stats.gobj("rounds_by_diff").gi(diff, 0).max((times.gi(diff, 0) > 0) as i64), 1);
    let daily = stats.gobj("daily_challenge");
    let oneups = stats.gi("total_1ups", 0);
    let coins = stats.gi("total_coins_earned", 0);
    let score = best_of(scores).max(r.score);
    match code {
        "first_round" => (rounds, 1),
        "five_rounds" => (rounds, 5),
        "ten_rounds" => (rounds, 10),
        "twenty_rounds" => (rounds, 20),
        "fifty_rounds" => (rounds, 50),
        "hundred_rounds" => (rounds, 100),
        "score_10" => (score, 10),
        "score_50" => (score, 50),
        "score_100" => (score, 100),
        "score_200" => (score, 200),
        "score_300" => (score, 300),
        "score_500" => (score, 500),
        "score_1000" => (score, 1000),
        "dynamic_start" => played("Dynamisch"),
        "hardcore_start" => played("Hardcore"),
        "impossible_start" => played("Unmöglich"),
        "nightmare_start" => played("Albtraum"),
        "hell_start" => played("Hölle"),
        // Dynamisch wird alle 5 Sekunden schneller
        "speed_demon" => (times.gi("Dynamisch", 0), 5),
        "hardcore_survivor" => (times.gi("Hardcore", 0), 20),
        "impossible_survivor" => (times.gi("Unmöglich", 0), 20),
        "nightmare_survivor" => (times.gi("Albtraum", 0), 15),
        "hell_survivor" => (times.gi("Hölle", 0), 10),
        "pickup_1up" => (oneups, 1),
        "pickup_3x_1up" => (oneups, 3),
        "pickup_10x_1up" => (oneups, 10),
        "pickup_5_in_run" => (r.oneups, 5),
        "coins_100" => (coins, 100),
        "coins_500" => (coins, 500),
        "coins_1000" => (coins, 1000),
        "coins_2500" => (coins, 2500),
        "daily_first" => (daily.gi("best_streak", 0), 1),
        "daily_streak_3" => (daily.gi("best_streak", 0), 3),
        "daily_streak_7" => (daily.gi("best_streak", 0), 7),
        "daily_streak_30" => (daily.gi("best_streak", 0), 30),
        "survive_60s" => (best_of(times).max(r.seconds), 60),
        "no_damage_run" => (r.clean_score, 20),
        "phoenix_revived" => (r.phoenix as i64, 1),
        _ => (0, 1),
    }
}

/// Noch gesperrte Erfolge, deren Ziel erreicht ist
fn newly_unlocked(have: &Obj, stats: &Obj, scores: &Obj, times: &Obj, r: &Round) -> Vec<&'static str> {
    all_codes().filter(|c| !have.gb(c, false)).filter(|c| { let (cur, goal) = progress(c, stats, scores, times, r); cur >= goal }).collect()
}

impl G {
    pub fn get_achievement_name(&self, code: &str) -> String {
        let n = d("achievement_defs").gv(code).and_then(|v| v.as_array()).map(|a| a[0].clone()).unwrap_or(Value::Null);
        n.gos(&self.lang()).or_else(|| n.gos("English")).unwrap_or_else(|| code.into())
    }
    pub fn get_achievement_description(&self, code: &str) -> String {
        let n = d("achievement_descriptions").gv(code).cloned().unwrap_or(json!({}));
        n.gos(&self.lang()).or_else(|| n.gos("English")).unwrap_or_default()
    }

    /// Schaltet alles Erreichte frei und zahlt die Coins aus. Mehr als zwei auf einmal (z. B. beim
    /// ersten Start nach dem Update) kommen als eine gemeinsame Meldung.
    pub fn check_achievements(&mut self, r: &Round) -> usize {
        // Coins zählen selbst für die Coin-Erfolge - deshalb wiederholen, bis nichts mehr dazukommt
        let (mut names, mut total) = (vec![], 0);
        loop {
            let new = newly_unlocked(&self.achievements, &self.stats, &self.saved_scores, &self.best_times, r);
            if new.is_empty() { break; }
            for code in new {
                self.achievements.insert(code.into(), json!(true));
                let coins = ach_coins(code);
                total += coins;
                for k in ["coins", "total_coins_earned"] { let v = self.stats.gi(k, 0) + coins; self.stats.insert(k.into(), json!(v)); }
                names.push((code, coins));
            }
        }
        if names.is_empty() { return 0; }
        println!("[Erfolge] neu: {} (+{} Coins)", names.iter().map(|n| n.0).collect::<Vec<_>>().join(", "), total);
        self.save_section("achievements", None);
        self.save_section("stats", None);
        if names.len() > 2 {
            let t = py_format(&self.get_text("ach_many"), &[&names.len().to_string()]);
            self.push_achievement_popup(&t, total);
        } else {
            for (c, coins) in &names { let t = self.get_achievement_name(c); self.push_achievement_popup(&t, *coins); }
        }
        names.len()
    }

    // ---------------- Meldung ----------------
    pub fn push_achievement_popup(&mut self, title: &str, coins: i64) {
        self.achievement_popup_queue.push(AchPopup { title: title.into(), coins, start_time: 0.0 });
    }
    /// Meldung unten in der Mitte, eine nach der anderen
    pub fn draw_achievement_popups(&mut self, bs: &Surface) {
        let now = now_secs();
        let Some(p) = self.achievement_popup_queue.first_mut() else { return; };
        if p.start_time == 0.0 { p.start_time = now; }
        let p = p.clone();
        let age = now - p.start_time;
        if age >= POPUP_SECS { self.achievement_popup_queue.remove(0); return; }
        let vis = ease_out((age / 0.3).min((POPUP_SECS - age) / 0.4).clamp(0.0, 1.0));
        let (sf, mf) = (self.small_font.clone(), self.menu_font.clone());
        let coins = (p.coins > 0).then(|| sf.render(&format!("+{}", p.coins), true, super::ui_c::readable(GOLD, self.is_dark_mode())));
        let cw = coins.as_ref().map(|c| c.get_width() + 24).unwrap_or(0);
        let max_w = self.WIDTH - 40;
        let title = mf.render_fit(&p.title, max_w - 88 - cw, self.get_text_color());
        let head = sf.render(&self.get_text("ach_unlocked"), true, muted_color(self.is_dark_mode()));
        let bw = (title.get_width().max(head.get_width()) + 88 + cw).max(300).min(max_w);
        let bh = 66;
        let r = Rect::new(self.WIDTH / 2 - bw / 2, self.HEIGHT - ((bh + 12) as f64 * vis) as i32, bw, bh);
        self.draw_card(bs, r, 14, true, Some(daily_color(self.is_dark_mode())), 2, false, None);
        self.draw_ach_badge(bs, r.x + 36, r.centery(), 17, true);
        bs.blit(&head, (r.x + 66, r.y + 10));
        bs.blit(&title, (r.x + 66, r.y + 32));
        if let Some(c) = coins { bs.blit(&c, (r.right() - c.get_width() - 18, r.centery() - c.get_height() / 2)); }
    }

    /// Medaille: gefüllt mit Haken = freigeschaltet, nur Ring = noch offen
    fn draw_ach_badge(&self, bs: &Surface, cx: i32, cy: i32, r: i32, unlocked: bool) {
        if unlocked {
            draw::circle(bs, daily_color(self.is_dark_mode()), (cx, cy), r, 0);
            let (a, b, c) = ((cx - r * 45 / 100, cy + r * 5 / 100), (cx - r * 10 / 100, cy + r * 40 / 100), (cx + r * 50 / 100, cy - r * 35 / 100));
            let tick = if self.is_dark_mode() { (32, 26, 58) } else { (255, 255, 255) };
            draw::line(bs, tick, a, b, 3);
            draw::line(bs, tick, b, c, 3);
        } else {
            draw::circle(bs, muted_color(self.is_dark_mode()), (cx, cy), r, 2);
        }
    }

    // ---------------- Liste ----------------
    /// Zeichnet die Liste in `area` (abgeschnitten) und gibt ihre volle Höhe zurück
    pub fn draw_achievement_list(&mut self, bs: &Surface, area: Rect, scroll: i32) -> i32 {
        let (sf, tf) = (self.small_font.clone(), self.tab_font.clone());
        let (text, muted, accent) = (self.get_text_color(), muted_color(self.is_dark_mode()), daily_color(self.is_dark_mode()));
        let gold = super::ui_c::readable(GOLD, self.is_dark_mode());
        let mut y = area.y - scroll;
        bs.set_clip(Some(area));
        for (cat, codes) in CATS.iter() {
            if y + HEAD_H > area.y && y < area.bottom() {
                bs.blit(&sf.render(&self.get_text(cat), true, accent), (area.x + 4, y + 6));
                let n = codes.iter().filter(|c| self.achievements.gb(c, false)).count();
                let ns = sf.render(&format!("{}/{}", n, codes.len()), true, muted);
                bs.blit(&ns, (area.right() - ns.get_width() - 12, y + 6));
            }
            y += HEAD_H;
            for code in codes.iter() {
                let r = Rect::new(area.x, y, area.w, ROW_H - 6);
                y += ROW_H;
                if r.bottom() <= area.y || r.y >= area.bottom() { continue; }
                let unlocked = self.achievements.gb(code, false);
                draw::rect(bs, self.get_panel_color(), r, 0, 9);
                draw::rect(bs, if unlocked { accent } else if self.is_dark_mode() { (74, 70, 100) } else { (206, 202, 226) }, r, 1, 9);
                self.draw_ach_badge(bs, r.x + 24, r.centery(), 11, unlocked);
                // rechts: Coins, darunter der Stand
                let cs = tf.render(&format!("+{}", ach_coins(code)), true, if unlocked { muted } else { gold });
                let (cur, goal) = progress(code, &self.stats, &self.saved_scores, &self.best_times, &Round::default());
                let count = (!unlocked && goal > 1).then(|| tf.render(&format!("{}/{}", cur.min(goal), goal), true, muted));
                let rw = cs.get_width().max(count.as_ref().map(|c| c.get_width()).unwrap_or(0));
                let tw = area.w - 46 - rw - 24;
                bs.blit(&sf.render_fit(&self.get_achievement_name(code), tw, if unlocked { text } else { muted }), (r.x + 46, r.y + 5));
                bs.blit(&tf.render_fit(&self.get_achievement_description(code), tw, muted), (r.x + 46, r.y + 27));
                match count {
                    Some(c) => {
                        bs.blit(&cs, (r.right() - cs.get_width() - 12, r.y + 7));
                        bs.blit(&c, (r.right() - c.get_width() - 12, r.y + 26));
                    }
                    None => bs.blit(&cs, (r.right() - cs.get_width() - 12, r.centery() - cs.get_height() / 2)),
                }
            }
            y += 8;
        }
        bs.set_clip(None);
        y + scroll - area.y
    }

    fn ach_area(&self) -> Rect {
        let w = (self.WIDTH - 60).min(760);
        Rect::new(self.WIDTH / 2 - w / 2, TOP, w, (self.HEIGHT - TOP - BOTTOM).max(60))
    }
    fn ach_back_rect(&self) -> Rect { Rect::new(self.WIDTH / 2 - 150, self.HEIGHT - 56, 300, 44) }

    pub fn draw_achievements_screen(&mut self) {
        self.fill_bg(true);
        let bs = self.base_surface.clone();
        let (w, area, back) = (self.WIDTH, self.ach_area(), self.ach_back_rect());
        self.draw_screen_title(&bs, &self.get_text("achievements"), 12);
        if w >= 700 { self.draw_coin_display(&bs); }
        let have = all_codes().filter(|c| self.achievements.gb(c, false)).count();
        let ps = self.small_font.render(&py_format(&self.get_text("ach_progress"), &[&have.to_string(), &all_codes().count().to_string()]), true, muted_color(self.is_dark_mode()));
        bs.blit(&ps, (w / 2 - ps.get_width() / 2, 72));
        self.draw_panel(&bs, Rect::new(area.x - 12, area.y - 8, area.w + 26, area.h + 16), 14, if self.is_dark_mode() { (74, 70, 100) } else { (206, 202, 226) }, 2);
        let total = self.draw_achievement_list(&bs, area, self._ach_scroll);
        self._ach_scroll = self._ach_scroll.clamp(0, (total - area.h).max(0));
        if total > area.h {
            let sh = (area.h * area.h / total).max(30);
            let sy = area.y + self._ach_scroll * (area.h - sh) / (total - area.h).max(1);
            draw::rect(&bs, muted_color(self.is_dark_mode()), Rect::new(area.right() + 6, sy, 5, sh), 0, 2);
        }
        let hov = back.collidepoint(self.get_mouse_pos_logical()) || self.nav_is_focused("achievements", 0, 1);
        self.draw_ui_button(&bs, back, &self.get_text("back"), BtnOpts { font: Some(self.menu_font.clone()), hovered: hov, ..Default::default() });
        // hier sieht man sie ja schon - keine Meldung über dem Zurück-Knopf
        self.achievement_popup_queue.clear();
        self.flip();
    }

    pub fn _achievements_events(&mut self) {
        let page = self.ach_area().h - ROW_H;
        for ev in self.event_get() {
            let mut close = false;
            match ev {
                Event::Quit => self.quit(),
                Event::KeyDown { key, .. } => {
                    if key == K_m || self.is_back_key(key) || self.is_nav_confirm(key) { close = true; }
                    else if key == K_PAGEUP { self._ach_scroll -= page; }
                    else if key == K_PAGEDOWN { self._ach_scroll += page; }
                    else {
                        match self.nav_direction(key) { Some("up") => self._ach_scroll -= ROW_H, Some("down") => self._ach_scroll += ROW_H, _ => {} }
                    }
                }
                Event::MouseWheel { y, .. } => self._ach_scroll -= y * 40,
                Event::MouseButtonDown { button: 1, .. } => close = self.ach_back_rect().collidepoint(self.get_mouse_pos_logical()),
                _ => {}
            }
            self._ach_scroll = self._ach_scroll.max(0);
            if close { self.play_sound(Snd::ClickBack); self.in_achievements_screen = false; self.in_more_menu = true; return; }
        }
    }

    pub fn open_achievements(&mut self) {
        // Mehrspieler-Runden zählen auch, werden aber erst hier geprüft
        self.check_achievements(&Round::default());
        self._ach_scroll = 0;
        self.in_more_menu = false;
        self.in_achievements_screen = true;
    }
}

fn ease_out(t: f64) -> f64 { 1.0 - (1.0 - t).powi(3) }

#[cfg(test)]
mod tests {
    use super::*;

    const LANGS: [&str; 5] = ["Deutsch", "English", "Русский", "Türkçe", "Schwiizerdütsch"];

    fn new(have: Value, stats: Value, scores: Value, times: Value, r: Round) -> Vec<&'static str> {
        newly_unlocked(&obj_of(&have), &obj_of(&stats), &obj_of(&scores), &obj_of(&times), &r)
    }

    #[test]
    fn neuer_spieler_hat_nichts() {
        assert!(new(json!({}), crate::data::d("default_stats").clone(), crate::game::save::default_highscores(), crate::game::save::default_highscores(), Round::default()).is_empty());
    }

    #[test]
    fn alte_spielstaende_zaehlen_nachtraeglich() {
        let stats = json!({"total_rounds": 12, "total_1ups": 3, "rounds_by_diff": {"Hölle": 1}});
        let got = new(json!({"first_round": true}), stats, json!({"Mittel": 55, "Custom": 900}), json!({"Hölle": 9, "Custom": 300}), Round::default());
        assert_eq!(got, ["score_10", "score_50", "five_rounds", "ten_rounds", "hell_start", "pickup_1up", "pickup_3x_1up"], "Custom zählt nicht, Vorhandenes nicht doppelt");
    }

    #[test]
    fn erfolge_aus_der_runde() {
        let e = || json!({});
        assert_eq!(new(e(), e(), e(), e(), Round { score: 30, clean_score: 20, seconds: 61, ..Default::default() }), ["score_10", "survive_60s", "no_damage_run"]);
        assert_eq!(new(e(), e(), e(), e(), Round { score: 9, oneups: 5, phoenix: true, ..Default::default() }), ["pickup_5_in_run", "phoenix_revived"]);
        assert_eq!(new(e(), e(), e(), e(), Round { score: 25, hits: 2, clean_score: 19, ..Default::default() }), ["score_10"]);
    }

    #[test]
    fn serie_der_herausforderung() {
        let e = || json!({});
        assert_eq!(new(e(), json!({"daily_challenge": {"best_streak": 7}}), e(), e(), Round::default()), ["daily_first", "daily_streak_3", "daily_streak_7"]);
        assert!(new(e(), json!({"daily_challenge": {"attempts": 4, "best": 9}}), e(), e(), Round::default()).is_empty());
    }

    #[test]
    fn jeder_erfolg_hat_ziel_und_texte() {
        let defs = d("achievement_defs");
        assert_eq!(all_codes().count(), defs.as_object().unwrap().len(), "alle Definitionen werden angezeigt");
        for c in all_codes() {
            assert!(ach_coins(c) > 0, "{c}");
            for l in LANGS {
                assert!(defs[c][0].gos(l).is_some_and(|t| !t.is_empty() && t.chars().all(|c| (c as u32) < 0x2000)), "{c} {l}");
                assert!(d("achievement_descriptions")[c].gos(l).is_some_and(|t| !t.is_empty()), "{c} {l}");
            }
        }
        for l in LANGS { for (cat, _) in CATS { assert!(d("texts")[l].gos(cat).is_some(), "{cat} {l}"); } }
    }
}
