# AOSP libcore에서 가져온 자바 기본 부품

안드로이드 앱이 쓰는 자바 기본 클래스(`Integer`, `ArrayList`, `HashMap` 등)의 소스다.
메아리 런타임은 이것을 DEX로 변환한 `crates/meari-runtime/core/core.dex`를 실행 파일에
담아 두고, 앱이 이 클래스들을 쓸 때 앱의 코드와 똑같이 해석기로 실행한다.

- 출처: https://android.googlesource.com/platform/libcore
- 버전: 태그 `android-6.0.1_r81` (커밋 `5bfcb2534dcdb777849221e4ff3e7f73484bd508`)
- 라이선스: Apache-2.0, 일부 퍼블릭 도메인. 파일별 분류는 `docs/THIRD-PARTY.md`.
  이 폴더의 `NOTICE`는 libcore의 것 그대로이고, `LICENSE`는 Apache-2.0 전문이다.
- `src/`의 파일 242개는 모두 **고치지 않은 원본**이다. 고치게 되면 그 파일 머리말과
  `docs/THIRD-PARTY.md`에 표시한다.

이 버전을 쓰는 이유: 안드로이드 7.0부터는 이 부품들이 OpenJDK(GPL v2 + Classpath 예외)
코드로 바뀌었다. 6.0까지는 Apache-2.0 계열이라 메아리 전체가 한 라이선스로 유지된다.

AOSP의 코드를 그대로 쓸 수 없는 클래스(기계어 라이브러리에 기대는 것)는 메아리가
직접 쓴다. 자바로 쓴 것은 `crates/meari-runtime/core/java/`에 있고, `build.sh`가 이
폴더의 것과 함께 `core.dex`에 넣는다. 같은 클래스가 양쪽에 있으면 `build.sh`가 멈춘다.

## 파일을 더할 때

```
git clone --depth 1 -b android-6.0.1_r81 https://android.googlesource.com/platform/libcore
LIBCORE_SRC=/path/libcore ./add.sh java/util/BitSet.java        # src/로 복사
R8_JAR=/path/r8lib.jar LIBCORE_SRC=/path/libcore ./build.sh     # core.dex 다시 만들기
# 메아리가 직접 쓴 안드로이드 부품을 컴파일하려면 android.jar(API 23)도 있어야 한다
# (우분투: apt install libandroid-23-java. 다른 곳에 있으면 ANDROID_JAR로 지정)
cargo test
```

1. 더하려는 파일의 머리말에서 라이선스를 확인한다 (GPL, ICU, fdlibm 고지 등이 있으면
   멈추고 `docs/THIRD-PARTY.md`의 조사 내용을 본다).
2. `add.sh`로 가져오고 `build.sh`로 변환한다. 컴파일에는 libcore 전체 소스가 필요하지만
   `core.dex`에는 `src/`에 있는 클래스만 들어간다.
3. 새 클래스가 기대는 다른 클래스나 네이티브 메서드가 없으면, 실행할 때 그 이름을 담은
   오류가 난다. 필요한 만큼 더 가져오거나 `crates/meari-runtime/src/intrinsics.rs`에
   Rust 구현을 더한다.
4. `docs/THIRD-PARTY.md`의 목록을 고치고, `testapps/corelib`에 진짜 자바와 비교하는
   검사를 더한다.
