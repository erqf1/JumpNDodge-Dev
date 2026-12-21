#!/bin/bash
# Tägliche Herausforderung Ende-zu-Ende (unsichtbar und stumm):
#  1. Die eigene Auswahl (Schwierigkeit, Modus, Klassik) ist nach dem Lauf wieder da - über Pause > Hauptmenü,
#     nach dem Spielende, nach "Neu starten" und auch, wenn das Fenster mitten im Lauf zugeht.
#  2. Derselbe Tag gibt in jeder Fenstergröße dieselben Hindernisse.
#  3. Tageswechsel, aktive Mods, einmalige Sicherung des Spielstands.
#  4. Tages-Rangliste gegen einen echten Server.
# Nutzung: tests/daily_e2e.sh [ausgabeordner]   (Debug-Build und unter Linux ein X-Display, z.B. xvfb-run)
set -u
cd "$(dirname "$0")/.."
OUT=${1:-$(mktemp -d)}
mkdir -p "$OUT"
BIN=target/debug/JumpNDodge
T=$(mktemp -d)
fail=0
ok() { echo "OK    $1"; }
bad() { echo "FEHLT $1"; fail=1; }
has() { if grep -aq -- "$2" "$OUT/$1.log"; then ok "$1: $2"; else bad "$1: $2"; fi; }
hasnt() { if grep -aq -- "$2" "$OUT/$1.log"; then bad "$1: NICHT $2"; else ok "$1: ohne $2"; fi; }
# play <name> <ordner> <größe> <skript> [VAR=wert ...]
play() {
  local n=$1 d=$2 size=$3 script=$4; shift 4
  mkdir -p "$T/$d"
  env JND_HIDDEN=1 JND_MUTE=1 JND_NO_GAMEPAD=1 JND_REPLAY_URL=http://127.0.0.1:9 JND_BASE_DIR="$T/$d" JND_WIN_SIZE="$size" JND_SCRIPT="$script" "$@" \
    timeout 150 $BIN > "$OUT/$n.log" 2>&1 || bad "$n: Exit-Code $?"
  grep -aq panicked "$OUT/$n.log" && bad "$n: Absturz"
}
start="5:cmd:run test_profile Test;6:cmd:run test_stat tutorial_seen true"

# --- 1. Auswahl bleibt erhalten -------------------------------------------------------------------
auswahl() {
  play auswahl a 800x600 "$start;8:cmd:run set_difficulty Albtraum;9:cmd:run test_mode klassik;10:cmd:run menu;12:cmd:run state vorher;\
20:cmd:run daily;100:cmd:run state lauf;105:key:escape;115:key:down;119:key:down;123:key:return;180:cmd:run state pause;\
190:cmd:run daily;260:key:escape;270:key:up;274:key:return;340:cmd:run state neu;345:cmd:run set_lives 1;800:key:r;870:cmd:run state nochmal;875:cmd:run set_lives 1;1330:key:m;1370:cmd:run state ende;\
1380:cmd:run daily;1460:cmd:run state zu;1465:close"
  play danach a 800x600 "$start;20:cmd:run state danach;25:quit"
}
# --- 2. Gleiche Hindernisse in jeder Fenstergröße ---------------------------------------------------
strecke() { play "strecke-$1" "s$1" "$1" "$start;10:cmd:run daily_date 2026-12-24;12:cmd:run daily;60:cmd:run god_mode;1300:quit" JND_TRACE_SPAWNS=1; }
# --- 3. Tageswechsel und Mods -----------------------------------------------------------------------
wechsel() {
  play wechsel w 800x600 "$start;10:cmd:run daily_date 2026-12-24;12:cmd:run daily;90:cmd:run add_score 12;95:cmd:run daily_date 2026-12-25;100:cmd:run set_lives 1;560:key:r;640:cmd:run add_score 15;645:cmd:run set_lives 1;1100:key:m;1130:quit"
}
mods() {
  # doppelt so schnell und neun Leben mehr - darf in der Herausforderung nichts ändern
  mkdir -p "$T/m/mods"
  printf 'jnd.modifier{ speed = 2.0, lives = 9 }\n' > "$T/m/mods/e2e.lua"
  play mods m 800x600 "$start;10:cmd:run daily_date 2026-12-24;12:cmd:run daily;60:cmd:run god_mode;700:cmd:run add_score 10;705:cmd:run god_mode off;706:cmd:run set_lives 1;1200:key:m;1230:cmd:run state ende;1240:quit" JND_TRACE_SPAWNS=1
}
auswahl & strecke 800x600 & strecke 1920x1080 & wait
strecke 500x400 & strecke 1000x1200 & wechsel & mods & wait

for t in vorher pause ende; do has auswahl "\[AUSWAHL\] $t klassik klassik=true Albtraum herausforderung=false runde=false"; done
for t in lauf neu nochmal zu; do has auswahl "\[AUSWAHL\] $t standard klassik=false .* herausforderung=true runde=true"; done
has danach "\[AUSWAHL\] danach klassik klassik=true Albtraum herausforderung=false"
hasnt danach "\[SPIELSTAND\]"

ref=$(grep -a "^\[SPAWN\]" "$OUT/strecke-800x600.log")
n=$(echo "$ref" | wc -l)
[ "$n" -ge 10 ] && ok "Strecke: $n Hindernisse" || bad "Strecke: nur $n Hindernisse"
for s in 500x400 1000x1200 1920x1080; do
  o=$(grep -a "^\[SPAWN\]" "$OUT/strecke-$s.log")
  # langsame Rechner schaffen weniger Schritte: so weit vergleichen, wie beide gekommen sind
  m=$(echo "$o" | wc -l); k=$((m < n ? m : n))
  if [ "$k" -ge 5 ] && [ "$(echo "$ref" | head -$k)" = "$(echo "$o" | head -$k)" ]; then ok "Strecke $s gleich ($k Hindernisse)"; else bad "Strecke $s weicht ab"; fi
done

has wechsel "\[Herausforderung\] 2026-12-24 .*Serie 1"
has wechsel "\[Herausforderung\] 2026-12-25 .*Serie 2"
has wechsel "\[Erfolge\] neu: .*daily_first"
has mods "1 Lua-Mod(s) geladen, 1 aktiv"
has mods "\[Herausforderung\] .*Serie 1"
m=$(grep -a "^\[SPAWN\]" "$OUT/mods.log" | head -5)
[ -n "$m" ] && [ "$m" = "$(echo "$ref" | head -5)" ] && ok "Strecke mit aktiver Mod gleich" || bad "Strecke mit aktiver Mod weicht ab"

# --- 4. Rangliste -----------------------------------------------------------------------------------
PORT=$((48500 + RANDOM % 500)); WS=$((PORT + 1000))
mkdir -p "$T/srv"
echo "{\"name\":\"Tagestest\",\"port\":$PORT,\"ws_port\":$WS,\"auto_update\":false,\"log_file\":\"\"}" > "$T/srv/server.json"
target/debug/JumpNDodge-Server --config "$T/srv/server.json" > "$OUT/server.log" 2>&1 &
SPID=$!
sleep 0.7
# lauf <name> <bild danach> <Schritt, ab dem ein Treffer zählt>
lauf() {
  play "$1" "$1" 800x600 "$start;8:cmd:run test_username $1;10:cmd:run daily;60:cmd:run god_mode;$2:cmd:run god_mode off;$(($2 + 1)):cmd:run set_lives 1;$(($2 + 500)):shot:$OUT/$1-ende.png;$(($2 + 510)):key:m;$(($2 + 540)):cmd:run daily_rewards;$(($2 + 640)):shot:$OUT/$1-karte.png;$(($2 + 645)):quit" JND_REPLAY_URL="http://127.0.0.1:$WS"
}
lauf Anna 700 & P1=$!; lauf Ben 1400 & P2=$!
wait $P1 $P2
top=$(curl -s --noproxy '*' "http://127.0.0.1:$WS/daily/top?date=$(date +%F)&user=Anna")
echo "Rangliste: $top"
case "$top" in *'"name":"Ben"'*'"name":"Anna"'*) ok "Rangliste: Ben vor Anna";; *) bad "Rangliste: Ben vor Anna";; esac
kill $SPID; wait $SPID 2>/dev/null
rm -rf "$T"
echo "Ausgabe: $OUT"
exit $fail
