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
