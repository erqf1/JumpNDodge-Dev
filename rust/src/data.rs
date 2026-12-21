//! Große Datentabellen aus JumpNDodge.py (automatisch extrahiert nach assets/data.json).

use serde_json::Value;
use std::sync::LazyLock;

pub static D: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../assets/data.json")).expect("data.json")
});

/// Eine Tabelle nach Python-Namen, z.B. `d("POWERS_DB")`
pub fn d(name: &str) -> &'static Value { &D[name] }

#[cfg(test)]
mod tests {
    use super::d;

    /// Zeichenkette ab dem ersten `"` lesen: (Inhalt, Rest)
    fn literal(s: &str) -> Option<(String, &str)> {
        let s = s.trim_start().strip_prefix('"')?;
        let (mut out, mut esc) = (String::new(), false);
        for (i, c) in s.char_indices() {
            if esc { out.push(c); esc = false; }
            else if c == '\\' { esc = true; }
            else if c == '"' { return Some((out, &s[i + 1..])); }
            else { out.push(c); }
        }
        None
    }

    fn sources(dir: &std::path::Path, out: &mut Vec<String>) {
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() { sources(&p, out); } else if p.extension().is_some_and(|x| x == "rs") { out.push(std::fs::read_to_string(p).unwrap()); }
        }
    }

    #[test]
    fn kurze_texte_in_allen_sprachen() {
        let mut src = vec![];
        sources(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut src);
        let map = d("inline_texts").as_object().unwrap();
        let (mut n, mut missing) = (0, vec![]);
        for s in &src {
            for part in s.split("tde(").skip(1) {
                let Some((de, rest)) = literal(part) else { continue; };
                let Some((en, _)) = rest.trim_start().strip_prefix(',').and_then(literal) else { continue; };
                n += 1;
                let ok = map.get(&format!("{de}|{en}")).and_then(|v| v.as_array()).is_some_and(|a| a.len() == 3 && a.iter().all(|t| t.as_str().is_some_and(|t| !t.is_empty())));
                if !ok { missing.push(format!("{de}|{en}")); }
            }
        }
        assert!(n > 200, "nur {n} Texte gefunden");
        assert!(missing.is_empty(), "ohne Übersetzung: {missing:#?}");
    }

    #[test]
    fn alle_sprachen_haben_dieselben_texte() {
        let t = d("texts").as_object().unwrap();
        let keys = |l: &str| t[l].as_object().unwrap().keys().cloned().collect::<std::collections::BTreeSet<_>>();
        for l in ["English", "Русский", "Türkçe", "Schwiizerdütsch"] {
            assert_eq!(keys("Deutsch").symmetric_difference(&keys(l)).collect::<Vec<_>>(), Vec::<&String>::new(), "{l}");
        }
    }
}
