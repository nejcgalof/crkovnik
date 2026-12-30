#!/usr/bin/env bash
# Ustvari projekt Android in vanj doda, kar je v tej mapi. Projekt sam ni v
# repozitoriju, ker ga Tauri ob vsaki verziji ustvari na novo.
set -euo pipefail
cd "$(dirname "$0")/.."
npm ci
npm run tauri -- android init --ci --skip-targets-install
npm run tauri -- icon icon.svg
cp -r android/project/. gen/android/
# Dovoljenje za zagon telefona doda WorkManager.
sed -i 's#^\( *\)</application>#\1    <receiver android:name=".WinnersReceiver" android:exported="false">\n\1        <intent-filter>\n\1            <action android:name="android.intent.action.BOOT_COMPLETED" />\n\1            <action android:name="android.intent.action.MY_PACKAGE_REPLACED" />\n\1        </intent-filter>\n\1    </receiver>\n&#' \
  gen/android/app/src/main/AndroidManifest.xml
grep -q WinnersReceiver gen/android/app/src/main/AndroidManifest.xml
# Povezave iz vabil odpre aplikacija; dovoljenje za to daje strežnik v assetlinks.json.
sed -i 's#^\( *\)</activity>#\1    <intent-filter android:autoVerify="true">\n\1        <action android:name="android.intent.action.VIEW" />\n\1        <category android:name="android.intent.category.DEFAULT" />\n\1        <category android:name="android.intent.category.BROWSABLE" />\n\1        <data android:scheme="https" android:host="crkovnik.crkovnik.workers.dev" android:pathPrefix="/s/" />\n\1    </intent-filter>\n&#' \
  gen/android/app/src/main/AndroidManifest.xml
grep -q autoVerify gen/android/app/src/main/AndroidManifest.xml
# Igra je samo pokončna; na ležečem telefonu za polja in tipkovnico ni prostora.
sed -i 's#^\( *\)android:name="\.MainActivity"#&\n\1android:screenOrientation="portrait"#' \
  gen/android/app/src/main/AndroidManifest.xml
grep -q 'screenOrientation="portrait"' gen/android/app/src/main/AndroidManifest.xml
cat android/dependencies.gradle.kts >> gen/android/app/build.gradle.kts
