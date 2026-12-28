#!/usr/bin/env bash
# Namesti APK v emulator in preklika aplikacijo ob lokalnem strežniku: prijava,
# nova verzija, obvestilo o zmagovalcih in izbris računa. Zaslon bere kot besedilo.
set -euo pipefail
PS4='+ $(date +%T) '
apk=$1
code=$2
app=si.nejcgalof.crkovnik
shots=${SHOTS:-shots}
mkdir -p "$shots"

shot() { adb exec-out screencap -p > "$shots/$1.png"; }
screen() {
  for _ in 1 2 3 4 5; do
    adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1 && adb shell cat /sdcard/ui.xml && return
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
  adb shell dumpsys notification --noredact | grep -A3 crkovnik | head -40 || true
  jobs_of_app || true
  adb logcat -d | grep -iE 'WM-|crkovnik|AndroidRuntime' | tail -80
  exit 1
}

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
tap "Račun že imam"
tap android.widget.EditText
adb shell input text "$code"
sleep 1
tap "Obnovi račun"
sleep 3
shot 1-nova-verzija
tap "Pozneje"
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
shot 3-nastavitve
tap "Skupine"
tap "Povabi v skupino"
sleep 2
shot 3c-vabilo
expect opened 'Chooser|Resolver|intentresolver'
adb shell input keyevent KEYCODE_BACK
sleep 1
tap "Nastavitve"
tap "Statistika"
expect_text() { screen | grep -q "$1"; }
expect expect_text "trenutni niz"
shot 3b-statistika
tap "Zapri"
adb shell input keyevent KEYCODE_HOME
sleep 2
shot 3a-ikona
adb shell am force-stop $app
adb shell am start -W -n $app/.MainActivity
sleep 5
echo "== razporejeni opomniki: $(adb shell dumpsys alarm | grep -c "$app/app.tauri.notification.TimedNotificationPublisher" || true)"

# Ponoči: ura je 5.00, telefon prevzame zmagovalce, a jih še ne pokaže.
adb root > /dev/null
sleep 5
adb wait-for-device
adb reverse tcp:8787 tcp:8787
adb shell settings put global auto_time 0
adb shell "date $(date -u -d tomorrow +%m%d)0400$(date -u -d tomorrow +%Y)"
adb shell input keyevent KEYCODE_HOME
jobs_of_app
line=$(jobs_of_app | head -1)
[ -n "$line" ] || { adb shell dumpsys jobscheduler | grep -i crkovnik | head -20; exit 1; }
id=$(sed -E 's#.*u0a[0-9]+/([0-9]+).*#\1#' <<< "$line")
space=
case "$line" in *androidx.work.systemjobscheduler*u0a*) space=androidx.work.systemjobscheduler ;; esac
echo "opravilo $id v prostoru ${space:--}"
# shellcheck disable=SC2086
adb shell cmd jobscheduler run -f ${space:+-n $space} $app "$id"
alarm_set() { adb shell dumpsys alarm | grep -q "$app/.WinnersReceiver"; }
expect alarm_set
if notified "Znani so zmagovalci"; then echo "Obvestilo je prišlo prezgodaj"; exit 1; fi
# Zjutraj, ko mine okno prvega alarma.
adb shell "date $(date -u -d tomorrow +%m%d)0711$(date -u -d tomorrow +%Y)"
expect notified "Znani so zmagovalci"
# Ob ponedeljkih je v prvi vrstici teden, sicer dan.
expect notified "Ana osvoji"
adb shell cmd statusbar expand-notifications
sleep 2
shot 4-obvestilo
adb shell cmd statusbar collapse
adb shell input keyevent KEYCODE_HOME

adb shell am start -W -n $app/.MainActivity
tap "Nastavitve"
for _ in 1 2 3; do adb shell input swipe 500 1700 500 300; sleep 1; done
shot 4a-nastavitve
tap "Izbriši račun"
tap "OK"
tap "Račun že imam"
shot 5-konec
echo "== aplikacija deluje"
