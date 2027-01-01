#!/usr/bin/env bash
# 해석기 검사용 DEX와 기대 결과를 다시 만든다. 결과물은 tests/fixtures에 커밋되어
# 있으므로 Cases.java를 고쳤을 때만 실행하면 된다.
#
#   tests/fixtures/interp.dex            Cases를 D8으로 변환한 것 (앱을 배포할 때의 방식)
#   tests/fixtures/interp-debug.dex      같은 것을 D8의 디버그 방식으로 변환한 것.
#                                        최적화를 덜 해서 다른 명령어들이 나온다
#   tests/fixtures/interp.expected.txt   같은 Cases를 진짜 자바(JVM)에서 돌린 결과
#
# 필요한 것: JDK 19 이상 (실수를 글자로 적는 방식이 19에서 고쳐졌다),
#            android.jar, R8/D8 jar (testapps/hello/build.sh 머리말 참고)
#
# 사용법: R8_JAR=/path/r8lib.jar [ANDROID_JAR=/path/android.jar] ./build.sh
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
fixtures="$here/../../tests/fixtures"
android_jar="${ANDROID_JAR:-/usr/lib/android-sdk/platforms/android-23/android.jar}"
: "${R8_JAR:?R8_JAR에 r8lib.jar 경로를 지정하세요}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

mkdir -p "$work/classes" "$work/dex" "$work/dex-debug"
javac -encoding UTF-8 --release 8 -Xlint:-options -d "$work/classes" \
    $(find "$here/src" -name '*.java')
# 깊은 재귀 검사를 위해 스택을 넉넉히 준다.
java -Xss16m -cp "$work/classes" dev.meari.interp.Expected > "$fixtures/interp.expected.txt"
# --min-api 24: 인터페이스의 default·static 메서드를 그대로 둔다.
classes=$(find "$work/classes" -name '*.class' ! -name 'Expected*')
d8() { java -cp "$R8_JAR" com.android.tools.r8.D8 --min-api 24 --lib "$android_jar" "$@" $classes; }
d8 --release --output "$work/dex"
d8 --debug --output "$work/dex-debug"
cp "$work/dex/classes.dex" "$fixtures/interp.dex"
cp "$work/dex-debug/classes.dex" "$fixtures/interp-debug.dex"
echo "만들었습니다: $fixtures/interp.dex, interp-debug.dex, interp.expected.txt"
