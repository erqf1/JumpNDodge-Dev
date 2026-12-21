//! Tägliche Herausforderung: der Tag bestimmt Schwierigkeit und Strecke, für alle gleich.
//!
//! Damit wirklich jeder denselben Lauf hat, hängt hier nichts von Fenstergröße, Powers oder Bildrate ab:
//! - Spielfeld fest `FIELD` (800x600), das Spiel zeigt es vergrößert bzw. verkleinert im Fenster.
//! - Boden und Fallblöcke haben je einen eigenen Zufallsstrom. Sonst würde ein Fallblock mehr oder weniger
//!   auch die Bodenhindernisse verschieben.
//! - Eigener, eingefrorener Zufallsgenerator (SplitMix64). `StdRng` darf sich mit einer neuen `rand`-Version
//!   ändern, dann hätten zwei Spielversionen verschiedene Läufe.
//!
//! Der Server benutzt dieselben Funktionen, um eingereichte Läufe zu prüfen (`max_score`).

use crate::sim2p::difficulty_obstacle_interval;

/// Festes Spielfeld der Herausforderung
pub const FIELD: (i32, i32) = (800, 600);
/// Ab so vielen Punkten zählt ein Lauf für Serie und Bonus
pub const MIN_SCORE: i64 = 10;
/// Mögliche Schwierigkeiten (Schwer doppelt: kommt am häufigsten)
pub const DIFFS: [&str; 4] = ["Mittel", "Schwer", "Schwer", "Hardcore"];
/// Anteil der 1-UPs unter den Boden-Ereignissen
const ONEUP_CHANCE: f64 = 0.015;

pub fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() { h ^= b as u64; h = h.wrapping_mul(0x0000_0100_0000_01b3); }
    h
}

/// Schwierigkeit und Startwert eines Tages (`YYYY-MM-DD`)
pub fn spec_for(date: &str) -> (&'static str, u64) {
    let h = fnv1a(&format!("jnd-daily-{date}"));
    (DIFFS[(h % DIFFS.len() as u64) as usize], h)
}

/// SplitMix64
#[derive(Clone, Debug)]
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Ganzzahl in a..=b
    fn int(&mut self, a: i64, b: i64) -> i64 { a + (self.next() % (b - a + 1).max(1) as u64) as i64 }
    fn unit(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ground { Block, OneUp }

/// Die Strecke eines Tages: liefert der Reihe nach Hindernisse und die Pause bis zum nächsten (ms)
#[derive(Clone, Debug)]
pub struct Course {
    pub difficulty: &'static str,
    delays: (i64, i64),
    ground: Rng,
    top: Rng,
}

impl Course {
    pub fn new(date: &str) -> Course {
        let (difficulty, seed) = spec_for(date);
        Course { difficulty, delays: difficulty_obstacle_interval(difficulty), ground: Rng(seed), top: Rng(seed ^ 0x5A5A_F00D_1234_9876) }
    }
    /// Pause bis zum nächsten Bodenhindernis
    pub fn ground_delay(&mut self) -> i64 { self.ground.int(self.delays.0, self.delays.1) }
    pub fn next_ground(&mut self) -> Ground { if self.ground.unit() < ONEUP_CHANCE { Ground::OneUp } else { Ground::Block } }
    /// Pause bis zum nächsten Fallblock (wie im normalen Spiel bei 800 Breite)
    pub fn top_delay(&mut self) -> i64 { self.top.int(900, 1600) }
    /// x-Position des nächsten Fallblocks
    pub fn next_top_x(&mut self) -> i32 { self.top.int(60, FIELD.0 as i64 - 110) as i32 }
}

/// So viele Punkte sind an diesem Tag nach `ticks` Logikschritten höchstens möglich (jeder Punkt ist ein
/// Bodenhindernis, das schon gekommen sein muss). Für die Prüfung auf dem Server.
pub fn max_score(date: &str, ticks: u64) -> i64 {
    let mut c = Course::new(date);
    let ms = (ticks * 1000 / 60) as i64;
    let mut t = c.ground_delay();
    let mut n = 0;
    while t <= ms {
        let d = c.ground_delay();
        if c.next_ground() == Ground::Block { n += 1; }
        t += d;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jeder_tag_eigener_lauf() {
        let days: Vec<_> = (1..=28).map(|d| spec_for(&format!("2026-12-{d:02}")).1).collect();
        let mut u = days.clone(); u.sort(); u.dedup();
        assert_eq!(u.len(), days.len(), "jeder Tag hat einen eigenen Startwert");
        for d in ["Mittel", "Schwer", "Hardcore"] {
            assert!((1..=31).any(|n| spec_for(&format!("2026-12-{n:02}")).0 == d), "{d} fehlt");
        }
    }

    /// Eingefroren: Ändern sich diese Werte, laufen verschiedene Spielversionen am selben Tag verschiedene Strecken.
    #[test]
    fn strecke_ist_eingefroren() {
        let mut c = Course::new("2026-12-24");
        let g: Vec<i64> = (0..6).map(|_| { let d = c.ground_delay(); c.next_ground(); d }).collect();
        let t: Vec<(i64, i32)> = (0..4).map(|_| (c.top_delay(), c.next_top_x())).collect();
        assert_eq!((c.difficulty, g, t), ("Schwer", vec![657, 1214, 783, 1232, 980, 800], vec![(1334, 160), (1106, 601), (1342, 350), (1515, 70)]));
    }

    #[test]
    fn boden_und_fallbloecke_stoeren_sich_nicht() {
        let mut a = Course::new("2026-12-21");
        let mut b = Course::new("2026-12-21");
        let ga: Vec<i64> = (0..50).map(|_| a.ground_delay()).collect();
        let gb: Vec<i64> = (0..50).map(|_| { b.top_delay(); b.next_top_x(); b.ground_delay() }).collect();
        assert_eq!(ga, gb);
        for _ in 0..500 { let x = b.next_top_x(); assert!((60..=690).contains(&x)); }
    }

    #[test]
    fn punkte_obergrenze() {
        assert_eq!(max_score("2026-12-21", 0), 0);
        let one_min = max_score("2026-12-21", 3600);
        assert!((25..=160).contains(&one_min), "{one_min}");
        assert!(max_score("2026-12-21", 7200) > one_min);
    }
}
