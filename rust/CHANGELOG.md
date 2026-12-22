# JumpNDodge – Änderungen

Alle Versionen der Rust Edition, neueste oben. Der Text für das jeweils nächste Release steht kurz in
`packaging/release-notes.md` (den benutzt der Release-Workflow als Release-Text).

## JumpNDodge 5.14.1

- Controller: Jeder angeschlossene Controller steuert Menüs und Spiel. Vorher war der zweite (auch wenn der erste längst abgezogen war, z. B. PlayStation nach Xbox) fest „Controller 2“ mit Pfeiltasten: ✕ bestätigte nichts, Powers gingen nicht. Feste Plätze gibt es nur noch im lokalen 2-Spieler-Modus, in der Reihenfolge der ersten Eingabe (`src/pg/pads.rs`).
- `data/debug.log` nennt beim Verbinden Name, USB-Kennung und Belegung des Controllers.

## JumpNDodge 5.14.0

- Tägliche Herausforderung (Hauptmenü → Tägliche Belohnungen): ein Lauf pro Tag, der für alle gleich ist. Festes Spielfeld 800 × 600, eigener eingefrorener Zufall (`jnd_core::daily`), ohne Powers und Mods. Serie und Bonus-Coins ab 10 Punkten, Verlauf der letzten 7 Tage, eigener Tages-Bestlauf als Geist. Die eingestellte Schwierigkeit und der Modus sind danach wieder da.
- Tages-Rangliste: Der Server prüft die eingereichten Läufe und führt die Liste (`/daily/run`, `/daily/top`, `/daily/ghost` auf dem WebSocket-Port, `server/src/daily.rs`). Läufe anderer ansehen, der Spieler direkt vor dir läuft als Geist mit. Netzwerk-Protokoll unverändert.
- Erfolge sind zurück (Mehr → Erfolge und Statistik): 38 Stück mit Fortschritt und Coins, früher Geschafftes wird nachgetragen. Neu dabei: vier Erfolge für die Herausforderung und „Hardcore-Überlebender“.
- Rund 220 Texte, die es nur auf Deutsch und Englisch oder fest im Code gab, sind jetzt in allen fünf Sprachen da (`inline_texts` in `data.json`; ein Test meldet fehlende).
- Einstellungen → Spiel → „Blitzen reduzieren“: kein weißes Aufblitzen, kein pulsierender roter Rand.
- Spielstand: einmalige Sicherung nach `data/backup-5.13.1/` vor dem ersten Start. Es kommen nur Felder dazu, 5.13.1 kann den Spielstand weiter lesen.
- Kleinigkeiten: lange Texte laufen nicht mehr über Knöpfe (Schwierigkeitsauswahl, Multiplayer, Replays), Profilauswahl zeigt die echte Rundenzahl, Mod-Statistik zeigt die echte Zahl der Mods, der Offline-Hinweis ist nicht mehr orange neben Grün.

## JumpNDodge 5.13.1

- Online-Räume haben immer 8 Plätze; die Auswahl der Spielerzahl beim Erstellen (und `run mp create … N`) ist weg. Der Server ignoriert `CreateRoom.max_players` (Protokoll unverändert, das Spiel schickt 8). Start wie bisher, sobald alle Anwesenden (mindestens 2) bereit sind oder der Chef startet.
- Server: `max_rooms: 0` (bzw. `JND_SERVER_MAX_ROOMS=0`) = unbegrenzt viele Räume, dann höchstens 10.000 Verbindungen (`UNLIMITED_MAX_CONNECTIONS`). Startanzeige zeigt „Räume: 16 (je 8 Plätze)“ bzw. „unbegrenzt“.
- Spiel: Raumzahl im Server-Browser und in der Lobby-Kopfzeile („3/16 Räume“, unbegrenzt „3/∞“).
- Windows-Installer: Desktop-Symbol nur bei der Erst-Installation (kein Uninstall-Eintrag, kein Spiel im Zielordner). Updates – auch still über den eingebauten Updater – legen kein gelöschtes Symbol mehr neu an.

## JumpNDodge 5.13.0

- Fünf neue eigene Breakcore-Songs mit Klavier, Chor und zerhackten Breaks: „Banners in the Rain“ (episch, 172 BPM), „Gearbreaker“ (mechanisch, 182 BPM), „Frostlight“ (eisig, 168 BPM), „Hollow Star“ (dunkel, 164 BPM), „Ember Rush“ (feurig, 180 BPM). Auswahl mit Vorschau unter Einstellungen → Sound; „Falling Pixels“ bleibt.
- Neue Musik-Engine (`src/game/music/`): Instrumente als Bausteine (Klavier, FM-Glocken, Zupfsaite, Supersaw/Pad, Chor, Sub/Reese, Drums, Riser/Impact/Rückwärts-Effekte), Songs als Arrangement-Funktionen, synthetischer Breakbeat zum Zerhacken, Sidechain, Hall/Echo, Stottern/Bandstopp, Limiter. Rendert parallel in 1–3 s, nur den gewählten Song, nahtlose Schleife; abgespielt ohne Kopie aus geteiltem Speicher.
- Bildausgabe über die GPU (wgpu: Vulkan/DX12/Metal/OpenGL) mit Skalierung und Vsync; fällt automatisch auf die CPU (softbuffer) zurück. Einstellung Darstellung → „Ausgabe: Automatisch / GPU / CPU“ (gilt ab dem nächsten Start), `JND_OUTPUT=cpu|gpu|auto` zum Testen.
- Musikauswahl: Vorschau-Farbe violett statt orange.

## JumpNDodge 5.12.1

- Online-Bildschirme (Freunde, Nachrichten, Clan, Rangliste, Spielersuche, Profile) im neuen Stil: Tabs, Listenzeilen und Rahmen wie im Rest des Spiels, ruhige Ladeanzeige, Suchfeld mit Platzhalter.

## JumpNDodge 5.12.0

- Eigener Song „Falling Pixels“ (emotionaler Breakcore, `src/game/music.rs`, komplett synthetisch): im Spiel und als ruhige Menü-Fassung; Auswahl „JumpNDodge“ unter Sound.
- Online: Ping jedes Spielers auf seiner Karte im Raum (`MyPing`/`Pings`), Server-Liste nach Ping sortiert.

## JumpNDodge 5.11.5

- Server-Startanzeige: mit Tunnel kein Hinweis mehr auf Portweiterleitung; Web-Zeile ohne kaputten Platzhalter.

## JumpNDodge 5.11.4

- Server: Verbindungsgrenze auf max_rooms × 8 + 64 (war noch × 2 + 32 aus der Zeit mit 2 Spielern pro Raum).

## JumpNDodge 5.11.3

- Cloudflare Tunnel direkt im Server-Programm (`server/src/tunnel.rs`): `tunnel_token` in server.json oder `TUNNEL_TOKEN`; startet cloudflared, startet es neu, lädt es bei Bedarf von GitHub. Docker-Startskript braucht dafür nichts mehr.

## JumpNDodge 5.11.2

- Server-Docker-Image mit eingebautem Cloudflare Tunnel: `TUNNEL_TOKEN` setzen, Hostname -> HTTP -> localhost:47801. Ohne Token aus.
- CasaOS-Paket: ein Container für Server + Tunnel, Umlaute repariert, neue Anleitung; `cloudflared-optional.yml` entfällt.

## JumpNDodge 5.11.1

- Controller-Vibration hörte nicht mehr auf: abgelaufene Vibrationen werden jetzt aktiv gestoppt, keine Stapelung mehr; standardmäßig aus.
- Neues Menü Einstellungen → Experimentell: Schnell fallen, Kurz springen, Controller-Vibration.
- Wiki auf den Stand von 5.11 gebracht.

## JumpNDodge 5.11.0

- Geister von Freunden: Bestläufe werden beim offiziellen Server gespeichert; in der Runde laufen bis zu 3 Freunde (gleiche Schwierigkeit) mit Namen mit.
- Replays teilen: in der Replay-Liste „Teilen“ (6-stelliger Code, wird kopiert), „Code eingeben“ zum Ansehen; Freundes-Rekorde stehen auch in der Liste.
- Server: Replays über HTTP auf dem WebSocket-Port (`/replays/...`), Einstellung `replays`.

## JumpNDodge 5.10.0

- Custom-Modus: Schalter „Neue Hindernisse (Beta)“ mit hohem Block, Hüpfball, Sprinter (rollt langsam an, dann schnell) und Laser-Balken (drunter bleiben, nicht springen).

## JumpNDodge 5.9.0

- Steuerung: Sprung vormerken (Druck bis 120 ms vor der Landung zählt), auch online; abschaltbar.
- Controller: Vibration bei Treffern (abschaltbar), RT springt, LT fällt schnell.
- Experimentell (Einstellungen > Spiel): Schnell fallen (S / ↓ / LT, eigene Taste) und Kurz springen (früh loslassen).

## JumpNDodge 5.8.0

- Server-Browser: öffentliche Server (Liste beim offiziellen Server), Server im eigenen Netzwerk (LAN) und zuletzt genutzte.
- Server: `listed` + `public_address` in der server.json tragen den Server in die öffentliche Liste ein (wird geprüft).
- Freunde einladen: im Raum Freunde auswählen; sie bekommen eine Nachricht und ein Banner mit „Beitreten“.

## JumpNDodge 5.7.0

- Kosmetik online sichtbar: Kopfbedeckung, Gesicht und Spur der anderen im Raum und in der Runde.
- Zuschauen: laufende Runden aus der Raumliste anschauen, danach auf einen freien Platz rücken.

## JumpNDodge 5.6.0

- Schnell spielen, Raum-Chef (starten, rauswerfen, privat), Schnell-Nachrichten (Tasten 1–4).
- Server auf CasaOS startet zuverlässig (Rechte im Datenordner), offizielles Paket ohne Tunnel-Container.

## JumpNDodge 5.5.0

- Bis zu 8 Spieler pro Raum; Server-Chat bleibt 24 Stunden.

## JumpNDodge 5.4.1 – 5.4.6

- Updater: Fehler beim Aktualisieren behoben.
- Pop-ups entfernt; alle Überschriften und Knöpfe im selben Stil.
- Server: Chat, WebSocket-Weg für Cloudflare Tunnel (`wss://`, automatisch ohne UDP-Antwort), Auto-Update;
  nur noch das Netzwerk-Protokoll entscheidet, ob man zusammen spielen kann.
- Bewegung: federnde Spielfigur (Strecken im Sprung, Quetschen und Nachwippen beim Landen),
  wippende Bodenhindernisse, Kristalle strecken sich im Fall und zerdrücken beim Aufprall.
- Spuren: das Band hinter dem Spieler ist weg, die Partikel ziehen sauber hinter dem Spieler heraus.
- Online-Feld in echter Bildschirmgröße (kleinster Bildschirm), Einstellungsknopf wieder im Menü,
  Desktop-Verknüpfung wird beim Update nicht neu angelegt.

## JumpNDodge 5.4.0

- Server-Chat, einheitliche Menüs, weiche Übergänge und mehr Spielgefühl.
- Zahnrad-Einstellungen, schnelleres Zeichnen, Combo-Zähler und neue Spuren.

## JumpNDodge 5.3.0

- Neue Grafik im Python-Stil (Pixel-Raster, harte Schatten), eigenes Texturwerk.
- Legacy-Grafik zeigt alles exakt wie das Python-Original.
- Menüs im neuen Look, Einstellungen aufgeräumt, Light Mode, Regeln für Mods.
- Updater lädt nie mehr das Server-Zip.

## JumpNDodge 5.2.2

- Alles läuft über mert.win statt jumpndodge.download.

## JumpNDodge 5.2.1

- Hauptmenü: unter dem Logo steht jetzt **RUST EDITION** (statt „Ein actionreiches Sprungspiel“).

## JumpNDodge 5.2.0

- **Sound für alle:** Klick, Zurück, Treffer, 1-UP und Game Over sind jetzt eingebaut (vorher war das Spiel ohne eigene
  Sounddateien stumm). Eigene Sounds in `data/sound` haben weiter Vorrang.
- **Replays-Menü:** Mehr → Replays – letzte Runde und deine Rekordläufe je Schwierigkeit ansehen.
- Kleinere Farbkorrekturen im Mehr-Menü.

## JumpNDodge 5.1.0

- **Replays:** Nach jeder Runde im Game Over „Replay (V)“ – mit Pause, 5 s spulen und 1×/2×/4× Tempo.
- **Rekord-Geist:** Dein bester Lauf der gewählten Schwierigkeit läuft halbtransparent mit (abschaltbar unter Einstellungen → Mehr).
- **Controller:** Xbox, PlayStation und andere Gamepads. Controller 1 steuert Menüs und Spiel, Controller 2 ist P2 im lokalen 2-Spieler-Modus.
  A springen/bestätigen · B/Start zurück/Pause · X/LB Power 1 · Y/RB Power 2 · Steuerkreuz/Stick laufen.
- **Lua-Mods:** Hauptmenü → Mods. Eigene Hindernisse, Spielwerte und Modi als `.lua`-Datei – sicher in einer Sandbox
  (kein Zugriff auf Dateien oder Netzwerk). „Beispiel-Mod anlegen“ zeigt, wie es geht; Anleitung: `LUA_MODS.md`.
  Runden mit Mods zählen getrennt und nicht online.

## JumpNDodge 5.0.1

- **Effekte:** Splitter bei Treffern, Funkeln beim 1-UP, Staub beim Landen und kurzes Bildschirmwackeln – im Einzelspieler,
  lokal zu zweit und online. Abschaltbar unter Einstellungen → Mehr → Effekte.
- Server als Docker-Image für CasaOS: `ghcr.io/erqf1/jumpndodge-server`.
- Updater: kleine Korrekturen.

---

## JumpNDodge 5.0.0 – Rust Edition

JumpNDodge ist komplett neu in Rust geschrieben und ab jetzt die Hauptversion. Dein Spielstand wird übernommen.

#### Neu
- **Online-Multiplayer:** Online → Multiplayer. VS oder Koop zu zweit, Räume mit 4-stelligem Code, Rematch.
  Offizieller Server oder per IP/Hostname verbinden – oder selbst einen Server hosten (Download unten, auch als Docker-Image für CasaOS).
- **Eingebauter Updater** wie bei Vidline & Co.: neue Versionen werden beim Start gefunden und mit einem Klick installiert.
  Der separate JumpNDodgeUpdater ist Geschichte.
- **Neue Grafik:** Spielfigur mit Glanz und Squash & Stretch, Hindernisse mit Warnstreifen, Kristall-Fallblöcke,
  türkises 1-UP-Herz, Boden mit Tempo-Markierungen und Hintergrund mit Farbverlauf.
- **Flüssig auf jedem Bildschirm:** Bildrate passend zum Monitor (144/165 Hz …), die Spiellogik läuft trotzdem genau gleich schnell.
- **Scharf bei jeder Skalierung:** gezeichnet wird in echter Bildschirmauflösung – auch bei 125/150 % und im Vollbild.
- Vollbild-Schalter (auch F11), FPS-Auswahl und Auto-Pause beim Wechsel in ein anderes Fenster (Einstellungen → Mehr).
- Startet sofort, eine einzige Datei, kein Python mehr.

#### Downloads
| System | Datei |
|---|---|
| Windows (Installer) | `JumpNDodge-windows-x64-setup.exe` |
| Windows (portabel) | `JumpNDodge-windows-x64.zip` |
| Linux (Debian/Ubuntu/Mint) | `jumpndodge_amd64.deb` |
| Linux (Arch/Manjaro) | `jumpndodge-x86_64.pkg.tar.zst` |
| Linux (portabel) | `jumpndodge-linux-x86_64.tar.gz` (mit `install.sh`) |
| macOS Apple Silicon / Intel | `JumpNDodge-macos-apple-silicon.dmg` / `JumpNDodge-macos-intel.dmg` |
| Eigener Server | `JumpNDodge-Server-*.zip` oder `ghcr.io/erqf1/jumpndodge-server` |

Oder einfach über **W Hub** installieren und aktuell halten.

#### Gut zu wissen
- Bestehende Installationen werden an Ort und Stelle aktualisiert, der Ordner `data` (Spielstand, eigene Sounds) bleibt.
- Linux mit der alten Python-Version: bitte einmal das `.deb`/Arch-Paket oder `jumpndodge-linux-x86_64.tar.gz` (`./install.sh`) installieren –
  der Spielstand in `~/.local/share/JumpNDodge` wird übernommen.
- macOS: Die App ist nicht von Apple beglaubigt – beim ersten Start Rechtsklick → Öffnen.
- Mods: die Rust Edition hat sichere Lua-Mods (Hauptmenü → Mods); Python-Mods (.py) laufen nur in der Python-Version.

---

**English:** JumpNDodge has been rewritten in Rust and is now the main version (your save is kept). New: online multiplayer
(versus/co-op, room codes, host your own server), new graphics, built-in updater, frame rate that matches your monitor, sharp rendering at
any scaling, fullscreen toggle (F11). Pick the file for your system from the table above or install it with W Hub.
