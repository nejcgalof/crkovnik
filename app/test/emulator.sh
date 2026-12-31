#!/usr/bin/env bash
# Namesti APK v emulator in preklika aplikacijo ob lokalnem strežniku: prijava,
# nova verzija, vabila, obvestili iz ozadja in izbris računa. Zaslon bere kot besedilo.
set -euo pipefail
PS4='+ $(date +%T) '
apk=$1
# Kar izpiše seed.js.
read -r link token group nickname <<< "$2"
app=si.nejcgalof.crkovnik
shots=${SHOTS:-shots}
mkdir -p "$shots"

shot() { adb exec-out screencap -p > "$shots/$1.png"; }
screen() {
  for _ in 1 2 3 4 5; do
    # Ukaz neuspeh včasih zamolči, zato star izpis najprej odstranimo.
    adb shell "rm -f /sdcard/ui.xml; uiautomator dump /sdcard/ui.xml > /dev/null 2>&1; cat /sdcard/ui.xml" && return
    sleep 1
  done
}
# Sredina prvega elementa, katerega besedilo se natančno ujema.
center() {
  screen | python3 -c '
import re, sys
import xml.etree.ElementTree as ET
want = sys.argv[1]
for n in ET.fromstring(sys.stdin.read()).iter("node"):
    if want in (n.get("text"), n.get("content-desc")) or want == n.get("class"):
        a, b, c, d = map(int, re.findall(r"-?\d+", n.get("bounds")))
        print((a + c) // 2, (b + d) // 2)
        sys.exit()
sys.exit(1)' "$1"
}
tap() {
  for _ in $(seq 30); do
    if at=$(center "Wait"); then
      # shellcheck disable=SC2086
      adb shell input tap $at
    fi
    if at=$(center "$1"); then
      # shellcheck disable=SC2086
      adb shell input tap $at
      sleep 1
      return
    fi
    sleep 1
  done
  echo "Na zaslonu ni: $1"
  screen | grep -oE '(text|content-desc)="[^"]+"' || true
  shot napaka
  adb logcat -b crash -d | tail -60
  adb logcat -d | grep -E 'RustStdout|chromium|Tauri' | tail -30 || true
  exit 1
}

jobs_of_app() {
  adb shell dumpsys jobscheduler | tr -d '\r' | grep 'JOB ' | grep "$app/androidx.work" | sort -u || true
}
notified() { adb shell dumpsys notification --noredact | tr -d '\r' | grep -E 'android.(title|text|bigText)=' | grep -q "$1"; }
expect() {
  for _ in $(seq 60); do
    if "$@"; then echo "== da: $*"; return; fi
    sleep 2
  done
  echo "Ni uspelo: $*"
  shot napaka
  adb shell uiautomator dump /sdcard/ui.xml || true
  screen | grep -oE '(text|content-desc)="[^"]+"|checked="true"' || true
  adb shell dumpsys notification --noredact | grep -A3 crkovnik | head -40 || true
  jobs_of_app || true
  adb logcat -d | grep -iE 'WM-|crkovnik|AndroidRuntime' | tail -80
  exit 1
}

expect_text() { screen | grep -q "$1"; }

# Svež emulator je počasen in rad pokaže, da se sistemski zaganjalnik ne odziva.
adb shell settings put global hide_error_dialogs 1
sleep 30
adb shell am broadcast -a android.intent.action.CLOSE_SYSTEM_DIALOGS > /dev/null
set -x
adb reverse tcp:8787 tcp:8787
adb install -r "$apk"
adb shell pm grant $app android.permission.POST_NOTIFICATIONS
adb logcat -c
adb shell am start -W -n $app/.MainActivity
# Novo verzijo ponudi že pred prijavo.
expect expect_text "Na voljo je nova verzija"
shot 1-nova-verzija
tap "Pozneje"
tap "Račun že imam"
tap android.widget.EditText
adb shell input text "$nickname"
adb shell input keyevent KEYCODE_TAB
adb shell input text "geslo-123"
sleep 1
shot 1b-prijava
tap "Prijavi se"
sleep 3
shot 2-vabilo
tap "Sprejmi"
sleep 2
shot 2-skupina
# Povezava iz sporočila, ko aplikacija že teče.
open_link() {
  adb shell am start -W -a android.intent.action.VIEW -c android.intent.category.BROWSABLE \
    -d "https://crkovnik.crkovnik.workers.dev/s/$link" -p $app
}
open_link
tap "Pridruži se"
sleep 2
shot 2-povezava
tap "Igra"
# Obrnjen telefon zaslona ne sme obrniti.
adb shell settings put system accelerometer_rotation 0
adb shell settings put system user_rotation 1
sleep 3
upright() {
  local size
  size=$(adb shell dumpsys window displays | grep -oE 'cur=[0-9]+x[0-9]+' | head -1)
  echo "zaslon: $size"
  size=${size#cur=}
  [ -n "$size" ] && [ "${size%x*}" -lt "${size#*x}" ]
}
expect upright
adb shell settings put system user_rotation 0
shot 2-igra
tap "Deli rezultat"
sleep 2
shot 2b-deljenje
opened() { adb shell dumpsys activity activities | grep -E 'ResumedActivity' | grep -qE "$1"; }
expect opened 'Chooser|Resolver|intentresolver'
adb shell input keyevent KEYCODE_BACK
sleep 1
tap "Pomen na portalu Fran"
expect opened 'com.android.chrome'
echo "== naslov: $(adb logcat -d | grep -oE 'dat=https://fran[^ ]*' | head -1)"
adb shell am start -W -n $app/.MainActivity
sleep 1
tap "Nastavitve"
tap "Po abecedi"
sleep 1
shot 3-nastavitve
# Včerajšnje poteze zmagovalke, odziv nanje in zgodovina skupine.
tap "Skupine"
tap "Druzba"
tap "Nazaj"
tap "Ana${nickname#Preizkus}: 1. poskus, 6 točk. Pokaži poteze."
sleep 2
tap "Bravo"
# Izpis zaslona po odzivu zastane, zato vprašamo strežnik, ali ga je dobil.
yesterday=$(TZ=Europe/Ljubljana date -d yesterday +%F)
reacted() {
  local family
  family=$(curl -fsS localhost:8787/v1/groups -H "authorization: Bearer $token" |
    python3 -c 'import json, sys; print(next(g["id"] for g in json.load(sys.stdin) if g["name"] == "Druzba"))')
  curl -fsS "localhost:8787/v1/groups/$family/days/$yesterday" -H "authorization: Bearer $token" |
    grep -q '"kind":"bravo"'
}
expect reacted
shot 3d-poteze
tap "Zapri"
tap "Zgodovina"
sleep 3
shot 3e-zgodovina
tap "Dan"
tap "Povabi v skupino"
shot 3c-povabi
tap "Deli povezavo"
sleep 2
shot 3c-vabilo
expect opened 'Chooser|Resolver|intentresolver'
adb shell input keyevent KEYCODE_BACK
sleep 1
tap "Zapri"
tap "Nastavitve"
tap "Statistika"
expect expect_text "trenutni niz"
shot 3b-statistika
tap "Zapri"
adb shell input keyevent KEYCODE_HOME
sleep 2
shot 3a-ikona
# Po 8.00 zamujeni izid pokaže že odprtje, pred 8.00 pa ga še ne sme.
hour=$(TZ=Europe/Ljubljana date +%-H)
if [ "$hour" -ge 8 ]; then expect notified "Znani so zmagovalci"; fi
adb shell am force-stop $app
# Ista povezava še ob hladnem zagonu.
open_link
expect expect_text "V tej skupini že igraš"
tap "Zapri"
sleep 5
# Ustavitev je obvestilo pobrisala, ponovno odprtje pa ga ne sme ponoviti.
if notified "Znani so zmagovalci"; then echo "Obvestilo se je ponovilo"; exit 1; fi
echo "== razporejeni opomniki: $(adb shell dumpsys alarm | grep -c "$app/app.tauri.notification.TimedNotificationPublisher" || true)"

# Medtem prispe vabilo, ki ga mora telefon opaziti sam.
curl -fsS "localhost:8787/v1/groups/$group/invites" -H "authorization: Bearer $token" \
  -H 'content-type: application/json' -d "{\"nickname\":\"$nickname\"}"

# Ponoči: ura je 5.00, telefon prevzame zmagovalce, a jih še ne pokaže.
adb root > /dev/null
sleep 5
adb wait-for-device
adb reverse tcp:8787 tcp:8787
adb shell settings put global auto_time 0
adb shell "date $(date -u -d tomorrow +%m%d)0400$(date -u -d tomorrow +%Y)"
adb shell input keyevent KEYCODE_HOME
jobs_of_app
mapfile -t jobs < <(jobs_of_app)
[ "${#jobs[@]}" -ge 2 ] || { adb shell dumpsys jobscheduler | grep -i crkovnik | head -20; exit 1; }
for line in "${jobs[@]}"; do
  id=$(sed -E 's#.*u0a[0-9]+/([0-9]+).*#\1#' <<< "$line")
  space=
  case "$line" in *androidx.work.systemjobscheduler*u0a*) space=androidx.work.systemjobscheduler ;; esac
  echo "opravilo $id v prostoru ${space:--}"
  # shellcheck disable=SC2086
  adb shell cmd jobscheduler run -f ${space:+-n $space} $app "$id" < /dev/null || true
done
expect notified "te vabi v skupino »Kolesarji«"
alarm_set() { adb shell dumpsys alarm | grep -q "$app/.WinnersReceiver"; }
expect alarm_set
# Posodobitev brez odprtja ne sme pokvariti jutranjega obvestila.
reminders() { adb shell dumpsys alarm | grep -c "$app/app.tauri.notification.TimedNotificationPublisher" || true; }
echo "== opomnikov pred posodobitvijo: $(reminders)"
adb install -r "$apk"
echo "== opomnikov po posodobitvi: $(reminders)"
expect alarm_set
if notified "Znani so zmagovalci"; then echo "Obvestilo je prišlo prezgodaj"; exit 1; fi
# Zjutraj, ko mine okno prvega alarma.
adb shell "date $(date -u -d tomorrow +%m%d)0711$(date -u -d tomorrow +%Y)"
expect notified "Znani so zmagovalci"
# Ob ponedeljkih je v prvi vrstici teden, sicer dan.
expect notified "Ana2\? osvoji"
adb shell cmd statusbar expand-notifications
sleep 2
shot 4-obvestilo
adb shell cmd statusbar collapse
adb shell input keyevent KEYCODE_HOME

adb shell am start -W -n $app/.MainActivity
# Včeraj odložena posodobitev se nov dan ponudi znova, vabilo pride za njo. Če se
# vabilo pokaže prvo, počakamo, da ga okno s posodobitvijo prekrije.
expect expect_text "Na voljo je nova verzija"
tap "Pozneje"
expect expect_text "Kolesarji"
shot 4b-vabilo
if notified "te vabi v skupino"; then echo "Obvestilo o vabilu je ostalo"; exit 1; fi
tap "Pozneje"
tap "Nastavitve"
for _ in 1 2 3; do adb shell input swipe 500 1700 500 300; sleep 1; done
shot 4a-nastavitve
tap "Izbriši račun"
tap "OK"
tap "Račun že imam"
shot 5-konec
echo "== aplikacija deluje"
