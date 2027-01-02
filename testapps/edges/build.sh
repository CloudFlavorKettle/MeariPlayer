#!/usr/bin/env bash
# edges.apk를 다시 만든다. 결과물은 tests/fixtures/edges.apk로 커밋되어 있으므로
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
out="$here/../../tests/fixtures/edges.apk"
android_jar="${ANDROID_JAR:-/usr/lib/android-sdk/platforms/android-23/android.jar}"
: "${R8_JAR:?R8_JAR에 r8lib.jar 경로를 지정하세요}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

mkdir -p "$work/classes" "$work/dex" "$work/stubs"
# 이 앱은 android.jar(API 23)에 없는 새 API(창 가장자리의 종류, 진동의 모양 등)를 쓴다.
# 그 모양만 적은 껍데기(stubs/)를 먼저 컴파일해 컴파일할 때만 쓰고, APK에는 넣지 않는다.
javac -encoding UTF-8 --release 8 -Xlint:-options -cp "$android_jar" -d "$work/stubs" \
    $(find "$here/stubs" -name '*.java')
javac -encoding UTF-8 --release 8 -Xlint:-options -cp "$work/stubs:$android_jar" \
    -d "$work/classes" $(find "$here/src" -name '*.java')
java -cp "$R8_JAR" com.android.tools.r8.D8 --min-api 21 --lib "$android_jar" \
    --output "$work/dex" $(find "$work/classes" -name '*.class')

aapt package -f -M "$here/AndroidManifest.xml" -I "$android_jar" -F "$work/edges.apk"
(cd "$work/dex" && zip -q -X "$work/edges.apk" classes.dex)

mkdir -p "$(dirname "$out")"
cp "$work/edges.apk" "$out"
echo "만들었습니다: $out"
