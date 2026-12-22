//! Zuordnung Controller -> virtuelle Tasten (ohne Hardware, damit sie testbar ist).
//!
//! Menüs, Einzelspieler und Online: jeder Controller steuert alles (W/A/S/D + Leertaste).
//! Nur im lokalen 2-Spieler-Modus gibt es feste Plätze: Wer zuerst gedrückt hat, ist Spieler 1,
//! der nächste Spieler 2 (Pfeiltasten). Abgezogene Controller geben ihren Platz frei.

use super::keys::*;
use gilrs::Button;
use std::collections::HashMap;

/// Was am Controller gedrückt ist
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Src { Btn(Button), StickLeft, StickRight, StickUp, StickDown }

/// Tasten, die sich dadurch ändern: (Taste, gedrückt)
pub type Change = Option<(i32, bool)>;

#[derive(Default)]
pub struct PadRouter {
    /// Controller in der Reihenfolge ihrer ersten Eingabe
    order: Vec<usize>,
    two_player: bool,
    /// gedrückt: (Controller, Quelle) -> Taste, wie sie beim Drücken galt
    held: HashMap<(usize, Src), i32>,
}

fn key_for(second: bool, s: Src) -> Option<i32> {
    use Button::*;
    if !second {
        Some(match s {
            Src::Btn(South) => K_SPACE, Src::Btn(East | Start) => K_ESCAPE,
            Src::Btn(West | LeftTrigger) => K_q, Src::Btn(North | RightTrigger) => K_e,
            // Trigger (LT/RT): springen bzw. schnell fallen - bequem mit dem Zeigefinger
            Src::Btn(RightTrigger2) => K_SPACE, Src::Btn(LeftTrigger2) => K_s,
            Src::Btn(Select) => K_m,
            Src::Btn(DPadUp) | Src::StickUp => K_w, Src::Btn(DPadDown) | Src::StickDown => K_s,
            Src::Btn(DPadLeft) | Src::StickLeft => K_a, Src::Btn(DPadRight) | Src::StickRight => K_d,
            _ => return None,
        })
    } else {
        Some(match s {
            Src::Btn(South | DPadUp | RightTrigger2) | Src::StickUp => K_UP, Src::Btn(DPadDown) | Src::StickDown => K_DOWN,
            Src::Btn(DPadLeft) | Src::StickLeft => K_LEFT, Src::Btn(DPadRight) | Src::StickRight => K_RIGHT,
            Src::Btn(Start | East) => K_ESCAPE,
            _ => return None,
        })
    }
}

impl PadRouter {
    pub fn set_two_player(&mut self, on: bool) { self.two_player = on; }

    pub fn is_held(&self, dev: usize, s: Src) -> bool { self.held.contains_key(&(dev, s)) }

    pub fn input(&mut self, dev: usize, s: Src, down: bool) -> Change {
        if !down {
            let k = self.held.remove(&(dev, s))?;
            return (!self.held.values().any(|x| *x == k)).then_some((k, false));
        }
        if !self.order.contains(&dev) { self.order.push(dev); }
        let second = self.two_player && self.order.first() != Some(&dev);
        let k = key_for(second, s)?;
        let was = self.held.values().any(|x| *x == k);
        self.held.insert((dev, s), k);
        (!was).then_some((k, true))
    }

    /// Linker Stick wie das Steuerkreuz (mit Hysterese); x: links/rechts, sonst hoch/runter
    pub fn stick(&mut self, dev: usize, x: bool, v: f32) -> Vec<(i32, bool)> {
        let (neg, pos) = if x { (Src::StickLeft, Src::StickRight) } else { (Src::StickDown, Src::StickUp) };
        let mut out = vec![];
        for (s, v) in [(neg, -v), (pos, v)] {
            let held = self.is_held(dev, s);
            if v > 0.55 && !held { out.extend(self.input(dev, s, true)); }
            if v < 0.35 && held { out.extend(self.input(dev, s, false)); }
        }
        out
    }

    /// Controller weg: gedrückte Tasten loslassen, Platz freigeben
    pub fn disconnect(&mut self, dev: usize) -> Vec<(i32, bool)> {
        let gone: Vec<Src> = self.held.keys().filter(|h| h.0 == dev).map(|h| h.1).collect();
        self.order.retain(|d| *d != dev);
        gone.into_iter().filter_map(|s| self.input(dev, s, false)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: Src = Src::Btn(Button::South);

    #[test]
    fn jeder_controller_steuert_alles() {
        // Xbox-Controller war zuerst da (auch noch angesteckt), dann kommt der PlayStation-Controller
        let mut r = PadRouter::default();
        assert_eq!(r.input(0, A, true), Some((K_SPACE, true)));
        assert_eq!(r.input(0, A, false), Some((K_SPACE, false)));
        assert_eq!(r.input(1, A, true), Some((K_SPACE, true)), "✕ bestätigt und springt");
        assert_eq!(r.input(1, A, false), Some((K_SPACE, false)));
        assert_eq!(r.input(1, Src::Btn(Button::West), true), Some((K_q, true)), "□ = Power 1");
        assert_eq!(r.stick(1, true, -0.9), vec![(K_a, true)]);
        assert_eq!(r.stick(1, true, 0.0), vec![(K_a, false)]);
    }

    #[test]
    fn zwei_spieler_nach_erster_eingabe() {
        let mut r = PadRouter::default();
        r.set_two_player(true);
        assert_eq!(r.input(5, A, true), Some((K_SPACE, true)));
        assert_eq!(r.input(2, A, true), Some((K_UP, true)));
        // P1 steckt ab: Taste geht hoch, der andere rückt nach
        assert_eq!(r.disconnect(5), vec![(K_SPACE, false)]);
        assert_eq!(r.input(2, A, false), Some((K_UP, false)));
        assert_eq!(r.input(2, A, true), Some((K_SPACE, true)));
    }

    #[test]
    fn keine_haengenden_tasten() {
        let mut r = PadRouter::default();
        r.input(0, A, true); r.input(0, A, false);
        r.set_two_player(true);
        assert_eq!(r.input(1, A, true), Some((K_UP, true)));
        r.set_two_player(false); // Runde vorbei, Knopf noch gedrückt
        assert_eq!(r.input(1, A, false), Some((K_UP, false)));
        // zwei Quellen für dieselbe Taste: erst loslassen, wenn beide weg sind
        assert_eq!(r.input(0, Src::Btn(Button::DPadLeft), true), Some((K_a, true)));
        assert_eq!(r.stick(0, true, -1.0), vec![]);
        assert_eq!(r.input(0, Src::Btn(Button::DPadLeft), false), None);
        assert_eq!(r.stick(0, true, 0.0), vec![(K_a, false)]);
    }
}
