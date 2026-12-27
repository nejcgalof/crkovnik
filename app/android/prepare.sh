#!/usr/bin/env bash
# Ustvari projekt Android in vanj doda, kar je v tej mapi. Projekt sam ni v
# repozitoriju, ker ga Tauri ob vsaki verziji ustvari na novo.
set -euo pipefail
cd "$(dirname "$0")/.."
npm ci
npm run tauri -- android init --ci --skip-targets-install
npm run tauri -- icon icon.svg
cp -r android/project/. gen/android/
sed -i 's#^\( *\)</application>#\1    <receiver android:name=".WinnersReceiver" android:exported="false" />\n&#' \
  gen/android/app/src/main/AndroidManifest.xml
grep -q WinnersReceiver gen/android/app/src/main/AndroidManifest.xml
cat android/dependencies.gradle.kts >> gen/android/app/build.gradle.kts
