#!/usr/bin/env bash
# src/의 자바 부품(AOSP 원본)과 crates/meari-runtime/core/java/의 자바 부품(메아리가
# 직접 쓴 것)을 DEX로 변환해 crates/meari-runtime/core/core.dex를 만든다.
# 결과물은 커밋되어 있으므로 자바 파일을 고치거나 더했을 때만 실행하면 된다.
#
# 이 파일들은 가져오지 않은 다른 libcore 클래스들도 참조한다. 컴파일할 때만 그
# 소스가 필요하고(LIBCORE_SRC), core.dex에는 위 두 폴더에 있는 클래스만 들어간다.
#
# 직접 쓴 부품에는 안드로이드 부품(android.*)도 있다. 이들은 런타임이 Rust로 구현한
# 클래스(View 등)를 참조하므로, 컴파일할 때만 android.jar에서 그 모양을 읽는다.
#
# crates/meari-runtime/core/nested/에는 Rust로 구현한 클래스의 안쪽 클래스들이 있다
# (ViewGroup.LayoutParams 등). 바깥 클래스는 껍데기라서 core.dex에 들어가지 않는다.
#
# 필요한 것: JDK, R8/D8 jar, libcore 소스 (README.md 참고), android.jar (API 23)
# 사용법: R8_JAR=/path/r8lib.jar LIBCORE_SRC=/path/libcore [ANDROID_JAR=/path/android.jar] ./build.sh
set -euo pipefail

here="$(cd "$(dirname "$0")" && pwd)"
own="$here/../../crates/meari-runtime/core/java"
out="$here/../../crates/meari-runtime/core/core.dex"
: "${R8_JAR:?R8_JAR에 r8lib.jar 경로를 지정하세요}"
android_jar="${ANDROID_JAR:-/usr/lib/android-sdk/platforms/android-23/android.jar}"
: "${LIBCORE_SRC:?LIBCORE_SRC에 libcore 소스 경로를 지정하세요}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/classes" "$work/empty" "$work/dex"

# src/가 앞에 있으므로 우리가 고친 파일이 원본보다 먼저 쓰인다.
sourcepath="$own:$here/src"
for module in luni libart dalvik xml json dex; do
    sourcepath="$sourcepath:$LIBCORE_SRC/$module/src/main/java"
done
(cd "$here/src" && find . -name '*.java' | sed 's#^\./##' | sort) > "$work/aosp.txt"
(cd "$own" && find . -name '*.java' | sed 's#^\./##' | sort) > "$work/own.txt"
# 같은 클래스가 양쪽에 있으면 안 된다.
dup="$(sort "$work/aosp.txt" "$work/own.txt" | uniq -d)"
[ -z "$dup" ] || { echo "AOSP 것과 직접 쓴 것이 겹칩니다: $dup" >&2; exit 1; }
sort "$work/aosp.txt" "$work/own.txt" > "$work/files.txt"
sed "s#^#$here/src/#" "$work/aosp.txt" > "$work/paths.txt"
sed "s#^#$own/#" "$work/own.txt" >> "$work/paths.txt"
# 경고는 많으므로 숨기고, 컴파일이 실패했을 때만 내용을 보여 준다.
# -implicit:none: 이름만 참조되는 다른 libcore 소스는 모양(선언)만 읽고 컴파일하지 않는다.
if ! javac -nowarn -Xlint:none -implicit:none -encoding UTF-8 -source 8 -target 8 \
    -bootclasspath "$work/empty" -cp "$android_jar" -Xprefer:source \
    -sourcepath "$sourcepath" -d "$work/classes" \
    @"$work/paths.txt" > "$work/javac.log" 2>&1; then
    grep -v -e '^warning:' -e '^Note:' "$work/javac.log" >&2
    exit 1
fi

# 위 두 폴더에 있는 파일에서 나온 클래스만 고른다 (안쪽 클래스 Foo$Bar 포함).
: > "$work/classes.txt"
while read -r file; do
    base="$work/classes/${file%.java}"
    [ -f "$base.class" ] || { echo "컴파일되지 않았습니다: $file" >&2; exit 1; }
    find "$(dirname "$base")" -maxdepth 1 \( -name "$(basename "$base").class" \
        -o -name "$(basename "$base")\$*.class" \) >> "$work/classes.txt"
done < "$work/files.txt"

# 런타임이 Rust로 구현한 클래스(View 등)의 안쪽 클래스들(LayoutParams, 리스너 인터페이스).
# 바깥 클래스는 컴파일을 위한 껍데기라서 넣지 않고, 이름에 $가 든 클래스만 넣는다.
nested="$here/../../crates/meari-runtime/core/nested"
mkdir -p "$work/nested"
if ! javac -nowarn -Xlint:none -encoding UTF-8 -source 8 -target 8 \
    -bootclasspath "$work/empty" -cp "$work/classes:$android_jar" \
    -sourcepath "$nested" -Xprefer:source -implicit:none -d "$work/nested" \
    $(find "$nested" -name '*.java' | sort) > "$work/javac.log" 2>&1; then
    grep -v -e '^warning:' -e '^Note:' "$work/javac.log" >&2
    exit 1
fi
find "$work/nested" -name '*$*.class' | sort >> "$work/classes.txt"

# --min-api 24: 가져온 인터페이스 가운데 돌려주는 타입을 좁힌 것(ConcurrentNavigableMap.keySet 등)은
# javac이 인터페이스 안에 이어 주는 메서드를 만든다. D8은 그런 메서드를 이 수준부터 받는다
# (메아리의 해석기는 인터페이스의 메서드 본문을 실행한다).
java -cp "$R8_JAR" com.android.tools.r8.D8 --release --min-api 24 --no-desugaring \
    --output "$work/dex" @"$work/classes.txt"
mkdir -p "$(dirname "$out")"
cp "$work/dex/classes.dex" "$out"
echo "만들었습니다: $out ($(wc -l < "$work/files.txt")개 파일, $(wc -l < "$work/classes.txt")개 클래스)"
