#!/usr/bin/env bash
# settings.apk를 다시 만든다. 결과물은 tests/fixtures/settings.apk로 커밋되어 있으므로
# 이 앱의 소스를 고쳤을 때만 실행하면 된다.
#
# 필요한 것:
#   - JDK (javac)
#   - aapt, android.jar  (우분투: apt install aapt libandroid-23-java)
#   - R8/D8 jar          (https://storage.googleapis.com/r8-releases/raw/<버전>/r8lib.jar)
#
# 사용법: R8_JAR=/path/r8lib.jar [ANDROID_JAR=/path/android.jar] ./build.sh
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
out="$here/../../tests/fixtures/settings.apk"
android_jar="${ANDROID_JAR:-/usr/lib/android-sdk/platforms/android-23/android.jar}"
: "${R8_JAR:?R8_JAR에 r8lib.jar 경로를 지정하세요}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

mkdir -p "$work/classes" "$work/dex" "$work/gen"
# 리소스를 묶고 R.java(리소스 번호 목록)를 만든다.
aapt package -f -m -J "$work/gen" -S "$here/res" -M "$here/AndroidManifest.xml" \
    -I "$android_jar" -F "$work/settings.apk"
javac -encoding UTF-8 --release 8 -Xlint:-options -cp "$android_jar" -d "$work/classes" \
    $(find "$here/src" "$work/gen" -name '*.java')
java -cp "$R8_JAR" com.android.tools.r8.D8 --min-api 21 --lib "$android_jar" \
    --output "$work/dex" $(find "$work/classes" -name '*.class')

(cd "$work/dex" && zip -q -X "$work/settings.apk" classes.dex)

mkdir -p "$(dirname "$out")"
cp "$work/settings.apk" "$out"
echo "만들었습니다: $out"
