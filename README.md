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

테스트 앱이 쓰는 기능만 구현되어 있어서 다른 앱은 아직 실행되지 않습니다. 없는 기능을
만나면 그 이름을 알려 주며 멈춥니다. 목표와 진행 상황은 [CLAUDE.md](CLAUDE.md)에 있습니다.

## 라이선스

[Apache License 2.0](LICENSE). 외부 코드와 도구는 [docs/THIRD-PARTY.md](docs/THIRD-PARTY.md)에 기록합니다.
