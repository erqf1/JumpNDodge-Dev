ERGEBNIS CLOUD-SESSION jumpndodge-weiterentwicklung

1. STATUS
Fertig: 5.14.0 ist veröffentlicht. Danach meldete der Nutzer, dass ein PlayStation-Controller nicht geht (Xbox geht).
Dafür liegt 5.14.1 fertig auf dem Branch, noch NICHT veröffentlicht: es fehlt ein Test mit echtem PlayStation-Controller.

2. BRANCH, COMMITS, PR, RELEASE, CI
- Branch: claude/gifted-allen-izhuz1 (Basis daily-challenge 1e66900)
- 5.14.0: 18fc835, e70418b, e997838, 42fc2d2, 2c2f5a4, gemergt nach main als 785f79e
- PR: https://github.com/erqf1/JumpNDodge-Dev/pull/2 (gemergt)
- Release/Tag v5.14.0 in erqf1/JumpNDodge (Latest, 12 Dateien) und erqf1/JumpNDodge-Archive (4 Zips), Docker-Image 5.14.0
- CI: PR-Lauf 50921877538 und Release-Lauf 50923656312 komplett grün
- 5.14.1 (Controller): da6ea37, nur auf dem Branch, kein PR, kein Tag. Testbuild über "Run workflow" ohne Tag.

3. WAS NEU IST
5.14.0:
- Tägliche Herausforderung: ein Lauf pro Tag, für alle gleich, festes Spielfeld, ohne Powers/Mods. Serie, Bonus ab
  10 Punkten, 7-Tage-Verlauf. Alte Auswahl ist danach wieder da, auch nach Pause, Neustart und Fenster-zu.
- Tages-Rangliste mit fremden Läufen zum Ansehen und Geist des Spielers davor.
- Erfolge wieder an (vorher absichtlich vorübergehend aus): 38 Stück, früher Geschafftes wird einmalig nachgezahlt.
- Rund 220 Texte jetzt in allen 5 Sprachen. Einstellung "Blitzen reduzieren".
- Einmalige Sicherung data/backup-5.13.1/ vor dem ersten Start.
5.14.1 (offen): jeder Controller steuert Menüs und Spiel; feste Plätze nur im lokalen 2-Spieler-Modus.
Wichtige Dateien: core/src/daily.rs, src/game/daily_challenge.rs, src/game/daily_net.rs, server/src/daily.rs,
src/game/achievements.rs, src/game/save.rs, src/pg/pads.rs, assets/data.json (inline_texts), tests/daily_e2e.sh

4. GETESTET / NICHT GETESTET
Getestet: cargo test --workspace, tests/mp_e2e.sh, tests/daily_e2e.sh (auch in der CI), Bilder bei 500x400 bis 1920x1080,
hell/dunkel, in mehreren Sprachen. 5.14.1: 35 Tests der Spiel-Datei, zwei simulierte Controller im Menü, Einzelspieler
und 2-Spieler-Modus.
NICHT getestet: echte Controller, Spielen von Hand unter Windows/macOS (dort nur CI), offizieller Server und mert.win
(von der Cloud aus gesperrt), Tages-Rangliste auf dem offiziellen Server.

5. IST 5.13.1 WEITER LADBAR?
Ja. Tag v5.13.1 ist in beiden Repos noch da, die Prüfsummen-Datei und das Linux-Paket ließen sich laden.
Mit den echten Release-Paketen (Linux) geprüft: 5.13.1 -> 5.14.0 -> 5.13.1 -> 5.14.0 mit demselben Spielstand; Profil,
Coins und Herausforderung bleiben erhalten, die Sicherung ist byte-gleich. Mit Debug-Builds zusätzlich Highscore, Serie
und Bonus. PROTO_VERSION unverändert (3), 5.13.1 und 5.14.0 spielten zusammen in einem Raum.
Wer auf 5.13.1 bleiben will: Einstellungen -> Updates -> automatische Suche aus, sonst wird 5.14 wieder angeboten.

6. OFFENE PUNKTE / NÄCHSTE SCHRITTE
- PlayStation-Controller mit dem 5.14.1-Testbuild ausprobieren. Geht er: PR nach main, dann build-rust.yml mit tag=v5.14.1.
  Geht er nicht: data/debug.log ansehen, dort stehen Name, USB-Kennung und Belegung des Controllers.
- Website auf den Server kopieren (website/jump/, vor allem wiki/index.html). Das Wiki auf dem Branch nennt schon 5.14.1.
- Prüfen, ob der offizielle Server sich auf 5.14.0 aktualisiert hat (Auto-Update, sobald niemand verbunden ist).
  Vorher zeigt die Tages-Rangliste "nicht erreichbar".
- Lokale Testversion bauen.
