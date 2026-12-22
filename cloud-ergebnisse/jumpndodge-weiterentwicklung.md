ERGEBNIS CLOUD-SESSION jumpndodge-weiterentwicklung

1. STATUS
Fertig. 5.14.0 und danach 5.14.1 (PlayStation-Controller) sind veröffentlicht.

2. BRANCH, COMMITS, PR, RELEASE, CI
- Branch: claude/gifted-allen-izhuz1 (Basis daily-challenge 1e66900)
- 5.14.0: 18fc835, e70418b, e997838, 42fc2d2, 2c2f5a4, Merge 785f79e
  PR https://github.com/erqf1/JumpNDodge-Dev/pull/2
- 5.14.1: da6ea37, a4a1e48, 1529f2a, Merge 7394bcf
  PR https://github.com/erqf1/JumpNDodge-Dev/pull/3
- Release/Tag v5.14.0 und v5.14.1 in erqf1/JumpNDodge (je 12 Dateien) und erqf1/JumpNDodge-Archive (je 4 Zips),
  dazu die Docker-Images des Servers
- CI: Release-Läufe 50923656312 (5.14.0) und 50931877934 (5.14.1) komplett grün. Der PR-Lauf 50931835490 steht auf
  "failure": GitHub hatte für den Job "macos apple-silicon" keinen Rechner frei, er ist nie gestartet. Alle anderen Jobs
  dort sind grün, derselbe Job ist im Release-Lauf grün.

3. WAS NEU IST
5.14.0:
- Tägliche Herausforderung: ein Lauf pro Tag, für alle gleich, festes Spielfeld, ohne Powers/Mods. Serie, Bonus ab
  10 Punkten, 7-Tage-Verlauf. Alte Auswahl ist danach wieder da, auch nach Pause, Neustart und Fenster-zu.
- Tages-Rangliste mit fremden Läufen zum Ansehen und Geist des Spielers davor.
- Erfolge wieder an (vorher absichtlich vorübergehend aus): 38 Stück, früher Geschafftes wird einmalig nachgezahlt.
- Rund 220 Texte jetzt in allen 5 Sprachen. Einstellung "Blitzen reduzieren".
- Einmalige Sicherung data/backup-5.13.1/ vor dem ersten Start.
5.14.1:
- Jeder Controller steuert Menüs und Spiel. Vorher war der zweite (auch PlayStation nach abgezogenem Xbox) fest
  "Controller 2". Feste Plätze nur noch im lokalen 2-Spieler-Modus: wer zuerst drückt, ist Spieler 1.
Wichtige Dateien (in rust/): core/src/daily.rs, src/game/daily_challenge.rs, src/game/daily_net.rs, server/src/daily.rs,
src/game/achievements.rs, src/game/save.rs, src/pg/pads.rs, assets/data.json (inline_texts), tests/daily_e2e.sh

4. GETESTET / NICHT GETESTET
Getestet: cargo test --workspace, tests/mp_e2e.sh, tests/daily_e2e.sh (alles auch in der CI), Bilder bei 500x400 bis
1920x1080, hell/dunkel, in mehreren Sprachen. Controller: simuliert im Menü, Einzelspieler und 2-Spieler-Modus, dazu ein
echter PlayStation-Controller vom Nutzer mit dem Testbuild.
NICHT getestet: zwei echte Controller zusammen, Spielen von Hand unter macOS, offizieller Server und mert.win (von der
Cloud aus gesperrt), Tages-Rangliste auf dem offiziellen Server.

5. IST 5.13.1 WEITER LADBAR?
Ja. Tag v5.13.1 ist in beiden Repos noch da, der Windows-Installer und das Linux-Paket lassen sich laden.
Mit den echten Release-Paketen (Linux) geprüft: 5.13.1 -> 5.14.0 -> 5.13.1 -> 5.14.0 mit demselben Spielstand; Profil,
Coins und Herausforderung bleiben erhalten, die Sicherung ist byte-gleich. Mit Debug-Builds zusätzlich Highscore, Serie
und Bonus. 5.14.1 ändert am Spielstand nichts. PROTO_VERSION unverändert (3), 5.13.1 und 5.14.0 spielten zusammen in
einem Raum.
Wer auf 5.13.1 bleiben will: Einstellungen -> Updates -> automatische Suche aus, sonst wird die neue Version angeboten.

6. OFFENE PUNKTE / NÄCHSTE SCHRITTE HAUPT-SESSION
- Website auf den Server kopieren (website/jump/, vor allem wiki/index.html, Stand 5.14.1).
- Prüfen, ob der offizielle Server sich auf 5.14.1 aktualisiert hat (Auto-Update, sobald niemand verbunden ist).
  Vorher zeigt die Tages-Rangliste "nicht erreichbar".
- Lokale Testversion bauen.
