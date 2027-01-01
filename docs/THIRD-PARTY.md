# 외부 코드·도구 기록

외부 코드를 가져오거나 의존성을 추가할 때, 먼저 라이선스를 확인하고 여기에 적는다.

## 가져온 소스 코드

없음.

바이너리 XML 파서(`crates/meari-apk/src/axml.rs`)는 AOSP `ResourceTypes.h`에 공개된
파일 형식을 참고해 직접 작성했으며, AOSP 코드를 복사하지 않았다.
DEX 파서(`crates/meari-dex`)도 AOSP 문서 "Dalvik Executable format"에 공개된 형식을
참고해 직접 작성했다. 명령어 표(`insn/table.rs`)는 AOSP 문서 "Dalvik bytecode"에 공개된
명령어 이름과 형식을 옮긴 것이다.
해석기(`crates/meari-runtime/src/exec`)는 같은 문서에 적힌 명령어의 동작과 자바 언어
명세의 계산 규칙을 보고 직접 작성했다. 자바 기본 클래스(`java.rs`)도 공개된 API의
동작을 직접 구현한 것으로, AOSP나 OpenJDK의 코드를 가져오지 않았다.

## Rust 의존성 (실행 파일에 포함됨)

| 크레이트 | 용도 | 라이선스 |
|---|---|---|
| zip | APK(zip) 읽기 | MIT |
| flate2, miniz_oxide, crc32fast 등 zip의 하위 의존성 | deflate 해제, CRC | MIT 또는 Apache-2.0 계열 |
| windows-sys (윈도우에서만) | Win32 API 호출 | MIT 또는 Apache-2.0 |

정확한 목록과 버전은 `Cargo.lock`과 `cargo tree`로 확인한다.

## 테스트 앱 빌드 도구 (저장소·실행 파일에 포함되지 않음)

`tests/fixtures`의 hello.apk, interp.dex, interp-debug.dex를 만들 때만 쓴다. 이 파일들에는
우리 자바 코드(와 D8이 그 코드에서 만들어 낸 람다용 클래스), 매니페스트만 들어 있다.
interp.expected.txt는 같은 자바 코드를 OpenJDK에서 실행해 얻은 출력이다.

| 도구 | 용도 | 라이선스 |
|---|---|---|
| aapt (우분투 `aapt` 패키지) | 매니페스트를 바이너리 XML로 변환, APK 포장 | Apache-2.0 |
| android.jar API 23 (우분투 `libandroid-23-java`) | 컴파일할 때 참조만 함 | Apache-2.0 |
| R8/D8 8.7.18 | 자바 클래스를 DEX로 변환 | BSD 3-Clause |

## AOSP 자바 기본 부품: 라이선스 조사 (아직 가져온 코드 없음)

자바 기본 부품(`java.lang`, `java.util` 등)을 AOSP에서 가져오기로 하고, 가져오기 전에
라이선스를 조사했다. 이 절은 조사 결과이며, 실제로 파일을 가져올 때 아래에 목록을 더한다.

- 출처: `https://android.googlesource.com/platform/libcore`
- 버전: 태그 `android-6.0.1_r81` (커밋 `5bfcb2534dcdb777849221e4ff3e7f73484bd508`)
- 방법: `luni`, `libart`, `dalvik`, `xml`, `json`의 `src/main/java` 아래 자바 파일 1,461개의
  머리말을 스크립트로 분류하고, 분류가 애매한 파일은 직접 열어 확인했다.
  머리말만 본 것이므로, 파일을 가져올 때 그 파일을 다시 확인한다.

| 머리말의 라이선스 | 파일 수 | 해당하는 곳 |
|---|---|---|
| Apache-2.0 (Apache Harmony에서 온 것) | 1,065 | `java.lang`, `java.util`, `java.io` 등 대부분 |
| Apache-2.0 (안드로이드가 쓴 것) | 219 | `libcore.*`, `dalvik.*`, 일부 `java.*` |
| 퍼블릭 도메인 (CC0) | 121 | `java.util.concurrent` 전체, `java.util`의 `ArrayDeque`·`Deque`·`Queue`·`AbstractQueue`·`NavigableMap`·`NavigableSet` |
| W3C 소프트웨어 라이선스 | 39 | `org.w3c.dom` 등 XML 인터페이스 |
| ICU 라이선스 (IBM) | 9 | `java.util.Grego`, `java.nio.charset`의 ICU 변환기, `libcore.icu` 일부 |
| MIT 계열 (kXML) | 2 | `org.kxml2.io` |
| 머리말 없음 | 6 | `org.xmlpull.v1` 5개, `java.util.prefs.NodeSet` |

(Apache와 퍼블릭 도메인 표시가 함께 있는 파일 2개는 Apache 쪽에 넣어 셌다.)

확인된 것:
- GPL인 파일은 없다. (안드로이드 7.0부터 들어온 OpenJDK 코드가 이 버전에는 없다.)
- 처음 가져올 범위인 `java.lang`, `java.util`(concurrent 포함)은 Apache-2.0과 퍼블릭
  도메인뿐이고, 예외는 둘이다.
  - `java/util/Grego.java`: ICU 라이선스. 달력 계산에만 쓰인다. 가져오지 않거나,
    가져온다면 ICU 라이선스 고지를 함께 둔다.
  - `java/lang/StrictMath.java`: Apache-2.0 머리말 아래에 fdlibm(Sun Microsystems)의
    고지가 있다. "이 고지를 보존하면 자유롭게 사용·복사·수정·배포"할 수 있는 조건이다.

가져올 때 지킬 것:
- Apache-2.0 제4조: 라이선스 사본을 함께 두고, 각 파일의 저작권·라이선스 머리말을
  그대로 두며, 고친 파일에는 고쳤다는 표시를 하고, libcore의 `NOTICE` 파일 중 해당하는
  부분(안드로이드, Apache Harmony, 그리고 포함했다면 ICU·fdlibm 등)을 배포물에 넣는다.
- 퍼블릭 도메인 파일은 조건이 없지만 머리말은 그대로 둔다.
- 머리말이 없는 파일과 XML 관련(W3C, kXML, xmlpull)은 지금 범위가 아니다. 필요해지면
  그때 다시 조사한다.
