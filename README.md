# 메아리 플레이어 (Meari Player)

가상머신 없이 윈도우에서 안드로이드 앱을 실행하는 것을 목표로 하는 오픈소스 프로그램입니다.
Wine처럼 앱의 요청을 가로채 윈도우 기능으로 대답합니다.

아직 시작 단계입니다. 직접 만든 테스트 앱들과, 진짜 앱 하나(F-Droid의 오픈소스 게임
[Dodge](https://f-droid.org/packages/com.dozingcatsoftware.dodge/))가 고치지 않은 채로 돌아갑니다.

![테스트 앱: 버튼을 누르기 전과 후](docs/screenshots/hello.png)

```
cargo run -- run tests/fixtures/hello.apk                  # 창을 띄워 실행 (윈도우)
cargo run -- run tests/fixtures/hello.apk --click 200,45   # 클릭하고 화면 내용을 글로 출력
cargo run -- manifest tests/fixtures/hello.apk             # 패키지 이름과 시작 Activity
cargo run -- dex tests/fixtures/hello.apk --code           # 클래스·메서드·명령어 목록
cargo run -- check 내앱.apk                                # 앱이 쓰는 기능 가운데 메아리에 없는 것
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

### 스스로 움직이는 앱

앱의 스레드, 예약된 일(Handler), 마우스(터치)와 키보드, 화면 넘어가기가 됩니다.

![테스트 앱: 공이 스스로 굴러가고, 누르거나 방향키로 옮긴다](docs/screenshots/motion.png)

![테스트 앱: 잠깐 뜨는 알림, 대화 상자, 설정 화면, 하나 고르기](docs/screenshots/settings.png)

![테스트 앱: 입력창에 글자를 치고 적는다](docs/screenshots/memo.png)

![테스트 앱: 목록, 켜고 끄는 단추, 막대, 그림, 도형 바탕](docs/screenshots/widgets.png)

```
cargo run -- run tests/fixtures/motion.apk                          # 창을 띄워 실행 (윈도우)
cargo run -- run tests/fixtures/motion.apk --headless --wait 5000   # 5초 흐른 뒤의 화면을 글로 출력
```

앱의 코드를 실행하는 부분(해석기, 쓰레기 수집)과 자바 기본 부품의 일부(숫자, 컬렉션, 문자열,
입출력, 파일 저장, 스레드)는 갖춰졌지만, 안드로이드 부품은 아직 위 앱들에 필요한 만큼만 있어서 대부분의 앱은
실행되지 않습니다. 없는 기능을 만나면 그 이름을 알려 주며 멈춥니다. 목표와 진행 상황은
[CLAUDE.md](CLAUDE.md)에 있습니다.

첫 목표였던 Dodge는 메뉴에서 게임을 시작해 마우스나 방향키로 공을 움직이며 판을 넘길 수
있고, 설정 화면도 열립니다. 두 번째로 된 앱은
[Simple Chess Clock](https://f-droid.org/packages/com.chessclock.android/)입니다 (시계, 대화
상자, 설정 화면이 되고, 벨소리는 아직 없습니다). 그 뒤로 계산기
[Expression Evaluator](https://f-droid.org/packages/dudeofx.eval/), 말판 놀이
[Patolli](https://f-droid.org/packages/ru.henridellal.patolli/), 메모장
[Page](https://f-droid.org/packages/com.page.bizzle/)도 됩니다. 남의 앱은 이 저장소에
들어 있지 않습니다.
직접 받아서 `meari run dodge.apk`로 실행합니다.

## 라이선스

[Apache License 2.0](LICENSE). 외부 코드와 도구는 [docs/THIRD-PARTY.md](docs/THIRD-PARTY.md)에 기록합니다.
