# 메아리 플레이어 (Meari Player)

가상머신 없이 윈도우에서 안드로이드 앱을 실행하는 것을 목표로 하는 오픈소스 프로그램입니다.
Wine처럼 앱의 요청을 가로채 윈도우 기능으로 대답합니다.

아직 시작 단계입니다. 지금 되는 것:

```
cargo run -- manifest tests/fixtures/hello.apk   # 패키지 이름과 시작 Activity
cargo run -- dex tests/fixtures/hello.apk        # 클래스·필드·메서드 목록 (--code로 명령어까지)
cargo run -- run tests/fixtures/hello.apk --click 200,50   # 실행 (만드는 중: 창 대신 화면 내용을 글로 출력)
```

목표와 진행 상황은 [CLAUDE.md](CLAUDE.md)에 있습니다.

## 라이선스

[Apache License 2.0](LICENSE). 외부 코드와 도구는 [docs/THIRD-PARTY.md](docs/THIRD-PARTY.md)에 기록합니다.
