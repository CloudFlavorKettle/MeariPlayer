# 메아리 플레이어 (Meari Player)

가상머신 없이 윈도우에서 안드로이드 앱을 실행하는 것을 목표로 하는 오픈소스 프로그램입니다.
Wine처럼 앱의 요청을 가로채 윈도우 기능으로 대답합니다.

아직 시작 단계입니다. 지금은 직접 만든 테스트 앱 하나가 뜹니다: 버튼을 누르면 글자가 바뀝니다.

![테스트 앱: 버튼을 누르기 전과 후](docs/screenshots/hello.png)

```
cargo run -- run tests/fixtures/hello.apk                  # 창을 띄워 실행 (윈도우)
cargo run -- run tests/fixtures/hello.apk --click 200,45   # 클릭하고 화면 내용을 글로 출력
cargo run -- manifest tests/fixtures/hello.apk             # 패키지 이름과 시작 Activity
cargo run -- dex tests/fixtures/hello.apk --code           # 클래스·메서드·명령어 목록
```

### 관리 창 (윈도우)

`meariw.exe`를 그냥 실행하면 관리 창이 뜹니다. 앱을 넣고(파일을 끌어다 놓아도 됩니다),
시작하고 끄고, 앱이 남긴 기록과 메아리에 아직 없어서 앱이 멈춘 기능을 볼 수 있습니다.
`.apk` 더블클릭 연결도 여기 설정에서 켜고 끕니다.

![관리 창: 앱을 실행 중인 모습](docs/screenshots/manager.png)

### .apk를 더블클릭으로 열기 (윈도우)

```
cargo build --release
target\release\meari register
```

이제 탐색기에서 `.apk` 파일을 더블클릭하면 콘솔 창 없이 앱 창이 뜹니다. 관리자 권한은
필요 없고, `meari unregister`로 되돌립니다. Rust 없이 써 보려면 GitHub Actions의 CI
실행에서 `meari-windows-x64` 아티팩트를 내려받아 압축을 풀고 `meari register`를 실행하세요.

앱의 코드를 실행하는 부분(해석기)과 자바 기본 부품의 일부(숫자, 컬렉션, 문자열, 입출력, 파일 저장)는
갖춰졌지만, 안드로이드 화면 부품은 아직 테스트 앱에 필요한 만큼만 있어서 다른 앱은
실행되지 않습니다. 없는 기능을 만나면 그 이름을
알려 주며 멈춥니다. 목표와 진행 상황은 [CLAUDE.md](CLAUDE.md)에 있습니다.

지금 목표는 진짜 앱 하나를 고치지 않고 실행하는 것입니다: F-Droid의 오픈소스 게임
[Dodge](https://f-droid.org/packages/com.dozingcatsoftware.dodge/). 리소스 읽기(앱 이름·글자·색)와
XML 화면 읽기, 직접 그리기(Canvas)가 되어 메뉴 화면까지 뜨고, 게임을 움직이게 할 스레드가
남았습니다.

## 라이선스

[Apache License 2.0](LICENSE). 외부 코드와 도구는 [docs/THIRD-PARTY.md](docs/THIRD-PARTY.md)에 기록합니다.
