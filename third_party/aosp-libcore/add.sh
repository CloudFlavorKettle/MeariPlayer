#!/usr/bin/env bash
# AOSP libcore의 자바 파일을 이 폴더의 src/로 가져온다 (고치지 않고 그대로 복사).
#
# 사용법: LIBCORE_SRC=/path/libcore ./add.sh java/util/ArrayList.java [...]
# LIBCORE_SRC는 README.md에 적힌 태그를 받아 둔 곳이다.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
: "${LIBCORE_SRC:?LIBCORE_SRC에 libcore 소스 경로를 지정하세요}"
for file in "$@"; do
    found=""
    for module in luni libart dalvik json xml; do
        if [ -f "$LIBCORE_SRC/$module/src/main/java/$file" ]; then
            found="$LIBCORE_SRC/$module/src/main/java/$file"
            break
        fi
    done
    [ -n "$found" ] || { echo "없습니다: $file" >&2; exit 1; }
    mkdir -p "$here/src/$(dirname "$file")"
    cp "$found" "$here/src/$file"
    echo "가져왔습니다: $file  (${found#"$LIBCORE_SRC"/})"
done
