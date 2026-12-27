#!/usr/bin/env bash
# Namesti APK v emulator, odpre aplikacijo, prijavi preizkusnega igralca, odda
# en poskus in račun na koncu izbriše. Zaslon bere kot besedilo.
set -euo pipefail
apk=$1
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
  adb logcat -d -t 400 | grep -iE 'crkovnik|chromium|AndroidRuntime|RustStdout|tauri' | tail -60
  exit 1
}

# Svež emulator je počasen in rad pokaže, da se sistemski zaganjalnik ne odziva.
adb shell settings put global hide_error_dialogs 1
sleep 30
adb shell am broadcast -a android.intent.action.CLOSE_SYSTEM_DIALOGS > /dev/null
adb install -r "$apk"
adb shell pm grant $app android.permission.POST_NOTIFICATIONS
adb logcat -c
adb shell am start -W -n $app/.MainActivity
tap android.widget.EditText
adb shell input text Preizkus
sleep 1
shot 1-prijava
tap "Začni igrati"
tap "Koda je shranjena"
shot 2-igra
echo "== razporejeni opomniki: $(adb shell dumpsys alarm | grep -c "$app/app.tauri.notification.TimedNotificationPublisher" || true)"
tap "Nastavitve"
shot 3-nastavitve
tap "Skupine"
shot 4-skupine
adb shell am force-stop $app
adb shell am start -W -n $app/.MainActivity
tap "Nastavitve"
adb shell input swipe 500 1500 500 300
sleep 1
tap "Izbriši račun"
shot 5-izbris
tap "OK"
tap "Račun že imam"
shot 6-konec
echo "== aplikacija deluje"
