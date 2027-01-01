#!/usr/bin/env bash
# 자바 기본 부품 검사용 DEX와 기대 결과를 다시 만든다. 결과물은 tests/fixtures에
# 커밋되어 있으므로 Cases.java를 고쳤을 때만 실행하면 된다.
#
#   tests/fixtures/corelib.dex            Cases를 D8으로 변환한 것
#   tests/fixtures/corelib.expected.txt   같은 Cases를 진짜 자바(JVM)에서 돌린 결과
#
# 필요한 것은 testapps/interp/build.sh와 같다.
# 사용법: R8_JAR=/path/r8lib.jar [ANDROID_JAR=/path/android.jar] ./build.sh
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
fixtures="$here/../../tests/fixtures"
android_jar="${ANDROID_JAR:-/usr/lib/android-sdk/platforms/android-23/android.jar}"
: "${R8_JAR:?R8_JAR에 r8lib.jar 경로를 지정하세요}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

mkdir -p "$work/classes" "$work/dex"
javac -encoding UTF-8 --release 8 -Xlint:-options -d "$work/classes" \
    $(find "$here/src" -name '*.java')
java -cp "$work/classes" dev.meari.corelib.Expected > "$fixtures/corelib.expected.txt"
classes=$(find "$work/classes" -name '*.class' ! -name 'Expected*')
java -cp "$R8_JAR" com.android.tools.r8.D8 --min-api 24 --lib "$android_jar" \
    --release --output "$work/dex" $classes
cp "$work/dex/classes.dex" "$fixtures/corelib.dex"
echo "만들었습니다: $fixtures/corelib.dex, corelib.expected.txt"
