//! Tages-Rangliste der Herausforderung: läuft über den Spiel-Server (gleiches HTTP wie die Replays).
//! Server ohne diese Funktion antworten mit 404, dann bleibt die Rangliste einfach leer.

use super::core::*;
use super::daily_challenge::{daily_color, muted_color, prev_day};
use super::replay::Recording;
use super::replay_net::{http_get, http_post, url_enc};
use super::state::{Snd, G};
use crate::pg::*;
use crate::util::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, PartialEq)]
pub struct Row { pub name: String, pub score: i64, pub secs: i64, pub ghost: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Board { pub total: i64, pub rank: Option<i64>, pub rows: Vec<Row> }
#[derive(Clone, Debug)]
pub enum BoardState { Loading, Ready(Board), Failed }

enum Msg { Board(String, Option<Board>), Rival(String, String, Vec<u8>), Submitted(String) }

struct Net {
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    boards: HashMap<String, (Instant, BoardState)>,
    /// Bestlauf des Spielers direkt vor mir: (Tag, Name, Replay)
    rival: Option<(String, String, Recording)>,
}
thread_local! {
    static NET: RefCell<Net> = RefCell::new({ let (tx, rx) = channel(); Net { tx, rx, boards: HashMap::new(), rival: None } });
}

pub fn parse_board(b: &[u8]) -> Option<Board> {
    let v: serde_json::Value = serde_json::from_slice(b).ok()?;
    let rows = v.garr("list").iter().map(|r| Row { name: take_chars(&r.gs("name", "?"), 24), score: r.gi("score", 0), secs: r.gi("secs", 0), ghost: r.gb("ghost", false) }).collect();
    Some(Board { total: v.gi("total", 0), rank: Some(v.gi("rank", 0)).filter(|r| *r > 0), rows })
}

/// Der nächste vor mir (ohne eigenen Eintrag: der Letzte der Liste), wenn sein Lauf als Geist da ist
fn rival_of(b: &Board) -> Option<&Row> {
    let i = match b.rank { Some(1) => return None, Some(r) => (r as usize).saturating_sub(2), None => b.rows.len().checked_sub(1)? };
    b.rows.get(i.min(b.rows.len().checked_sub(1)?)).filter(|r| r.ghost)
}

impl G {
    /// Antworten aus dem Hintergrund einsortieren
    pub fn poll_daily_net(&mut self) {
        NET.with(|n| {
            let mut n = n.borrow_mut();
            while let Ok(m) = n.rx.try_recv() {
                match m {
                    Msg::Board(d, b) => { n.boards.insert(d, (Instant::now(), b.map(BoardState::Ready).unwrap_or(BoardState::Failed))); }
                    Msg::Rival(d, name, b) => if let Some(r) = Recording::decode(&b) { n.rival = Some((d, name, r)); },
                    // eigener Lauf ist drin: Liste beim nächsten Blick neu holen
                    Msg::Submitted(d) => { n.boards.remove(&d); }
                }
            }
        });
    }

    /// Stand der Rangliste eines Tages; holt sie bei Bedarf im Hintergrund (höchstens einmal pro Minute)
    pub fn daily_board_state(&mut self, date: &str) -> Option<BoardState> {
        self.poll_daily_net();
        let base = self.replay_base()?;
        let me = self.current_profile_username.clone().unwrap_or_default();
        let ghosts = self.settings.gb("friend_ghosts", true);
        NET.with(|n| {
            let mut n = n.borrow_mut();
            if let Some((at, st)) = n.boards.get(date) {
                if at.elapsed() < Duration::from_secs(60) { return Some(st.clone()); }
            }
            // alte Liste stehen lassen, solange die neue unterwegs ist
            let shown = match n.boards.get(date) { Some((_, s @ BoardState::Ready(_))) => s.clone(), _ => BoardState::Loading };
            n.boards.insert(date.to_string(), (Instant::now(), shown.clone()));
            let (tx, d) = (n.tx.clone(), date.to_string());
            std::thread::spawn(move || {
                let b = http_get(&format!("{}/daily/top?date={}&user={}", base, url_enc(&d), url_enc(&me.to_lowercase()))).ok().and_then(|b| parse_board(&b));
                let rival = b.as_ref().and_then(rival_of).map(|r| r.name.clone()).filter(|_| ghosts);
                let _ = tx.send(Msg::Board(d.clone(), b));
                if let Some(name) = rival {
                    if let Ok(g) = http_get(&format!("{}/daily/ghost?date={}&user={}", base, url_enc(&d), url_enc(&name.to_lowercase()))) { let _ = tx.send(Msg::Rival(d, name, g)); }
                }
            });
            Some(shown)
        })
    }

    /// Neuen Tagesbestwert einreichen (nur mit Online-Profil). Ist „Bestläufe teilen“ aus, hebt der Server
    /// nur die Punkte auf, nicht den Lauf.
    pub fn submit_daily_run(&mut self, date: &str, rec: &Recording) {
        if rec.score <= 0 { return; }
        let (Some(user), Some(base)) = (self.current_profile_username.clone(), self.replay_base()) else { return; };
        let key = self.replay_key();
        let ghost = self.settings.gb("ghost_share", true) as u8;
        let url = format!("{}/daily/run?date={}&user={}&ghost={}&key={}", base, url_enc(date), url_enc(&user), ghost, key);
        let data = rec.encode();
        let d = date.to_string();
        let tx = NET.with(|n| n.borrow().tx.clone());
        std::thread::spawn(move || match http_post(&url, &data) {
            Ok(t) => { println!("[Herausforderung] eingereicht: {}", t); let _ = tx.send(Msg::Submitted(d)); }
            Err(e) => println!("[Herausforderung] Einreichen fehlgeschlagen: {}", e),
        });
    }

    /// Geister für den Lauf: eigener Bestlauf von heute und der Spieler direkt vor mir
    pub fn daily_ghosts(&mut self, date: &str) -> (Option<Recording>, Vec<(String, Recording)>) {
        self.poll_daily_net();
        let own = if self.settings.gb("ghost", true) { self.load_daily_recording(date) } else { None };
        let rival = if self.settings.gb("friend_ghosts", true) {
            NET.with(|n| n.borrow().rival.as_ref().filter(|r| r.0 == date).map(|r| (r.1.clone(), r.2.clone())))
        } else { None };
        (own, rival.into_iter().collect())
    }

    /// Bildschirm „Rangliste“ der Herausforderung: heute und gestern, Läufe ansehen
    pub fn run_daily_board(&mut self) {
        let mut clock = Clock::new();
        let mut tab = 0usize;
        let mut scroll = 0i32;
        let (rtx, rrx) = channel::<Option<Recording>>();
        let mut busy = false;
        let mut failed: Option<Instant> = None;
        let me = self.current_profile_username.clone().unwrap_or_default().to_lowercase();
        loop {
            if let Ok(r) = rrx.try_recv() {
                busy = false;
                match r { Some(r) => { self.run_replay(&r); if self.sound_enabled { self.play_menu_music(); } } None => failed = Some(Instant::now()) }
            }
            let fps = self.target_fps();
            clock.tick(fps);
            self.sync_window_size();
            let today = self.daily_today();
            let date = if tab == 0 { today.clone() } else { prev_day(&today) };
            let state = self.daily_board_state(&date);
            self.fill_bg(true);
            let bs = self.base_surface.clone();
            let (w, h) = (self.WIDTH, self.HEIGHT);
            let mp = self.get_mouse_pos_logical();
            let dark = self.is_dark_mode();
            let (tc, vc, mc) = (self.get_text_color(), daily_color(dark), muted_color(dark));
            self.draw_title_shadow(&bs, &self.get_text("daily_challenge"), 20);
            let sf = self.small_font.clone();
            let pw = 560.min(w - 40);
            let px = w / 2 - pw / 2;
            let tw = (pw - 10) / 2;
            let tabs = [Rect::new(px, 84, tw, 38), Rect::new(px + tw + 10, 84, tw, 38)];
            let panel = Rect::new(px, 136, pw, h - 136 - 84);
            let back = Rect::new(w / 2 - 100, h - 62, 200, 44);
            let foc = |g: &G, i: usize| g.nav_is_focused("daily_board", i, 3);
            for (i, k) in ["daily_challenge_today", "daily_board_yesterday"].iter().enumerate() {
                let hot = tabs[i].collidepoint(mp) || foc(self, i);
                self.draw_tab(&bs, tabs[i], &self.get_text(k), &sf, tab == i, hot);
            }
            self.draw_panel(&bs, panel, 14, (110, 80, 210), 2);
            let mut rows: Vec<(Rect, String)> = vec![];
            let note = |s: &str, y: i32, c| { let t = sf.render_fit(s, pw - 32, c); bs.blit(&t, (w / 2 - t.get_width() / 2, y)); };
            let rh = 34;
            let list = Rect::new(panel.x + 10, panel.y + 12, panel.w - 20, panel.h - 48);
            let mut max_scroll = 0;
            match &state {
                Some(BoardState::Ready(b)) if !b.rows.is_empty() => {
                    max_scroll = (b.rows.len() as i32 * rh - list.h).max(0);
                    bs.set_clip(Some(list));
                    for (i, r) in b.rows.iter().enumerate() {
                        let row = Rect::new(list.x, list.y + i as i32 * rh - scroll, list.w, rh - 4);
                        if row.bottom() < list.top() || row.top() > list.bottom() { continue; }
                        let mine = !me.is_empty() && r.name.to_lowercase() == me;
                        let hot = r.ghost && row.collidepoint(mp) && list.collidepoint(mp);
                        let base = self.get_panel_color();
                        if mine { draw::rect(&bs, super::ui_c::mix(base, super::ui_c::ACCENT, 0.35), row, 0, 0); }
                        else if hot { draw::rect(&bs, super::ui_c::mix(base, super::ui_c::ACCENT, 0.18), row, 0, 0); }
                        else if i % 2 == 0 { draw::rect(&bs, super::ui_c::mix(base, tc, 0.04), row, 0, 0); }
                        let ty = row.y + (row.h - sf.get_height()) / 2;
                        let ns = sf.render(&format!("{}.", i + 1), true, if i < 3 { vc } else { mc });
                        bs.blit(&ns, (row.x + 44 - ns.get_width(), ty));
                        bs.blit(&sf.render_fit(&r.name, row.w - 230, tc), (row.x + 58, ty));
                        let ss = sf.render(&r.score.to_string(), true, tc);
                        bs.blit(&ss, (row.right() - 92 - ss.get_width(), ty));
                        let ts = sf.render(&format!("{}:{:02}", r.secs / 60, r.secs % 60), true, mc);
                        bs.blit(&ts, (row.right() - 34 - ts.get_width(), ty));
                        if r.ghost {
                            // Dreieck = Lauf ansehen
                            let (tx, my) = (row.right() - 20, row.centery());
                            draw::polygon(&bs, if hot { vc } else { mc }, &[(tx, my - 6), (tx, my + 6), (tx + 9, my)], 0);
                            rows.push((row.clip(&list), r.name.clone()));
                        }
                    }
                    bs.set_clip(None);
                    if max_scroll > 0 {
                        let sh = (list.h * list.h / (list.h + max_scroll)).max(24);
                        draw::rect(&bs, mc, Rect::new(panel.right() - 8, list.y + (list.h - sh) * scroll / max_scroll, 4, sh), 0, 0);
                    }
                }
                Some(BoardState::Ready(_)) => note(&self.get_text("daily_board_empty"), panel.centery() - 20, mc),
                Some(BoardState::Loading) => note(&self.get_text("loading"), panel.centery() - 20, mc),
                _ => note(&self.get_text("daily_board_error"), panel.centery() - 20, mc),
            }
            scroll = scroll.clamp(0, max_scroll);
            let foot = if busy { self.get_text("loading") }
                else if failed.map(|t| t.elapsed().as_secs() < 4).unwrap_or(false) { self.get_text("daily_board_error") }
                else if me.is_empty() { self.get_text("daily_board_need_profile") }
                else if let Some(BoardState::Ready(Board { total, rank: Some(r), .. })) = &state { py_format(&self.get_text("daily_challenge_rank"), &[&r.to_string(), &total.to_string()]) }
                else { String::new() };
            if !foot.is_empty() { note(&foot, panel.bottom() - 28, if me.is_empty() || busy { mc } else { vc }); }
            self.draw_ui_button(&bs, back, &self.get_text("back"), BtnOpts { font: Some(sf.clone()), hovered: back.collidepoint(mp) || foc(self, 2), ..Default::default() });
            self.flip();
            let all = [tabs[0], tabs[1], back];
            for ev in self.event_get() {
                match ev {
                    Event::Quit => self.quit(),
                    Event::KeyDown { key, .. } => {
                        if self.is_back_key(key) || key == K_m { self.play_sound(Snd::ClickBack); return; }
                        if let Some(d) = self.nav_direction(key) {
                            let cur = self.nav_get_focus("daily_board", 3);
                            self.nav_set_focus("daily_board", nav_move(&all, cur, d));
                        } else if self.is_nav_confirm(key) {
                            match self.nav_get_focus("daily_board", 3) {
                                Some(2) => { self.play_sound(Snd::ClickBack); return; }
                                Some(i) => { self.play_sound(Snd::Click); tab = i; scroll = 0; }
                                None => {}
                            }
                        }
                    }
                    Event::MouseWheel { y, .. } => scroll -= y * 34,
                    Event::MouseButtonDown { button: 1, .. } => {
                        let p = self.get_mouse_pos_logical();
                        if back.collidepoint(p) { self.play_sound(Snd::ClickBack); return; }
                        if let Some(i) = tabs.iter().position(|t| t.collidepoint(p)) { self.play_sound(Snd::Click); tab = i; scroll = 0; }
                        else if let Some((_, name)) = rows.iter().find(|r| r.0.collidepoint(p)).filter(|_| !busy) {
                            if let Some(base) = self.replay_base() {
                                self.play_sound(Snd::MenuClick);
                                busy = true;
                                let (tx, url) = (rtx.clone(), format!("{}/daily/ghost?date={}&user={}", base, url_enc(&date), url_enc(&name.to_lowercase())));
                                std::thread::spawn(move || { let _ = tx.send(http_get(&url).ok().and_then(|b| Recording::decode(&b))); });
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(n: &str, s: i64, g: bool) -> Row { Row { name: n.into(), score: s, secs: 60, ghost: g } }

    #[test]
    fn rangliste_lesen() {
        let b = parse_board(br#"{"date":"2026-12-21","total":2,"rank":2,"list":[{"name":"Anna","score":90,"secs":75,"ghost":true},{"name":"Ben","score":40,"secs":31,"ghost":false}]}"#).unwrap();
        assert_eq!(b, Board { total: 2, rank: Some(2), rows: vec![Row { name: "Anna".into(), score: 90, secs: 75, ghost: true }, Row { name: "Ben".into(), score: 40, secs: 31, ghost: false }] });
        assert_eq!(parse_board(br#"{"total":0,"rank":0,"list":[]}"#).unwrap().rank, None);
        assert!(parse_board(b"nicht gefunden").is_none(), "alter Server");
    }

    #[test]
    fn naechster_gegner() {
        let rows = vec![row("a", 90, true), row("b", 50, true), row("c", 20, false)];
        let b = |rank| Board { total: 3, rank, rows: rows.clone() };
        assert_eq!(rival_of(&b(Some(1))), None, "Erster hat niemanden vor sich");
        assert_eq!(rival_of(&b(Some(2))).unwrap().name, "a");
        assert_eq!(rival_of(&b(Some(3))).unwrap().name, "b");
        assert_eq!(rival_of(&b(None)), None, "Letzter teilt seinen Lauf nicht");
        assert_eq!(rival_of(&b(Some(80))), None);
        assert_eq!(rival_of(&Board::default()), None);
    }
}
