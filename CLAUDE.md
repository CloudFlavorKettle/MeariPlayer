# 메아리 플레이어 (Meari Player)

## 목표
가상머신 없이 윈도우에서 안드로이드 앱을 실행하는 범용 오픈소스 프로그램.
Wine처럼 앱의 요청을 가로채 윈도우 기능으로 대답한다.
재미로 시작하는 장기 프로젝트. 완벽 호환은 방향이고, 작게 되는 것부터 늘린다.

지향하는 모습: 윈도우가 안드로이드 앱을 원래부터 아는 것처럼 보이고 동작한다.
앱을 윈도우용으로 변환하지 않는다. 폰에서 안드로이드가 맡는 자리(앱을 읽고 실행하는
부품)를 윈도우 위에 만들고, 앱은 그대로 그 위에서 돈다.
- `.apk`를 더블클릭하면 바로 열린다.
- 앱마다 자기 창과 작업 표시줄 아이콘을 갖고, 시작 메뉴에 나온다.
- 복사·붙여넣기, 파일, 알림이 윈도우 것과 이어진다.
- "플레이어"라는 껍데기 창은 보이지 않는다.

## 원리
1. 앱 코드 실행: DEX 바이트코드를 해석한다.
2. 앱의 요청에 응답: 화면, 입력, 파일, 소리 등 안드로이드 API를
   윈도우 기능으로 구현한다.

## 구성
- 메아리 플레이어: 사용자가 쓰는 창
- 메아리 런타임: APK 로딩, DEX 실행, 안드로이드 API 구현
- 메아리 링크: 다른 프로그램과의 연결 (나중에)

## 설계 원칙
- 실행기는 인터페이스로 분리해 나중에 JIT/AOT로 교체할 수 있게 한다.
- 미구현 API는 조용히 넘기지 말고 클래스·메서드 이름을 로그로 남긴다.
- 지금은 최적화보다 정확성과 테스트를 우선한다.
- AOSP 등 외부 코드를 가져올 때는 라이선스를 먼저 확인하고
  `docs/THIRD-PARTY.md`에 기록한다.

## 지키는 선 (저작권과 보호 장치)
- 남의 앱 파일(APK)을 저장소에 넣거나 메아리와 함께 배포하지 않는다. 사용자가 자기 앱을
  가져온다. 시험용으로 받은 앱은 작업 폴더에만 두고 커밋하지 않는다. 저장소의 테스트 앱은
  직접 만든 것만이다.
- 복제 방지, 부정행위 방지, 기기 인증 같은 보호 장치를 뚫거나 속이는 기능을 만들지 않는다.
  그런 검사에 걸리는 앱은 "안 됨"으로 둔다.
- 구글 플레이 서비스 등 남의 소유인 부품을 함께 배포하지 않는다.
- 남의 이름과 로고를 메아리의 것처럼 쓰지 않는다 ("안드로이드 앱을 실행한다"는 설명만).

## 확정된 결정
- 구현 언어: Rust (stable). 라이선스: Apache-2.0.
- 화면: 윈도우 기본 컨트롤을 쓰지 않는다. 뷰가 `Canvas` 인터페이스에 직접 그리고,
  Win32 구현과 테스트용 헤드리스 구현이 같은 인터페이스를 쓴다.
- 객체 힙: 핸들(인덱스) 방식. 쓰레기 수집은 표시하고 쓸어 내기(객체를 옮기지 않는다).
- 손상된 입력(APK, DEX, 바이너리 XML)에서 패닉하지 않고 오류를 돌려준다.
- 사용자에게 보이는 메시지와 코드 주석은 한국어로 쓴다.
- 앱의 파일은 `%LOCALAPPDATA%\Meari\<패키지 이름>\`에 둔다 (윈도우 밖에서는
  `$XDG_DATA_HOME/meari` 또는 `~/.local/share/meari`. 환경 변수 `MEARI_DATA_DIR`로 바꿀 수
  있다). 앱은 이 폴더를 폰에서처럼 `/data/data/<패키지 이름>/`으로 본다.
- 공유 저장소(폰의 "내 파일")는 앱마다 따로 둔다: 그 폴더 안의 `sdcard`. 앱은 이 컴퓨터의
  다른 파일과 다른 앱의 파일을 보지 못한다.
- 자바 기본 부품은 안드로이드 6.0(API 23)의 AOSP 소스에서 가져온다. 이 버전의 부품은
  Apache-2.0 계열이라 메아리 전체가 한 라이선스로 유지된다. 요즘 버전의 부품은
  OpenJDK에서 온 GPL v2 + Classpath 예외라서 쓰지 않는다. 가져오는 파일은 하나씩
  라이선스를 확인하고 `docs/THIRD-PARTY.md`에 적는다.

## 폴더 구조
```
crates/
  meari-apk/       zip 열기, 바이너리 XML, 매니페스트, 리소스 표 (있음)
  meari-dex/       DEX 파서, 명령어 디코더, 주석(annotations.rs)  (있음)
  meari-runtime/   메아리 런타임                                 (있음)
    runtime.rs       클래스 준비, 객체, 메서드 호출
    exec/            Executor 트레이트 + 해석기 (JIT 교체 지점). Dalvik 명령어 전부
      cache.rs         해석기가 한 번 찾은 것 기억하기 (클래스·필드·메서드 번호, 풀어 둔 명령어)
    heap.rs          객체 저장소 (핸들 방식): 만들기, 표시하기, 쓸어 내기
    gc.rs            쓰레기 수집: 언제 할지, 어디서부터 찾을지(뿌리)
    java.rs          런타임이 직접 구현하는 자바 클래스 (Object, Class, Throwable과 기본 예외,
                     Enum, System, ThreadLocal, java.lang.reflect.Array)
    lowlevel.rs      자바 기본 부품의 맨 밑: 필드·배열 칸을 자리 번호로 읽고 쓰기(Unsafe), 약한 참조,
                     운영체제의 난수
    threads.rs       스레드(차례대로 조금씩 돌리기), 잠금(synchronized)·wait·notify, 시계,
                     메인 스레드의 할 일 줄(Handler가 맡긴 것)
    reflect.rs       이름으로 메서드·생성자 찾아 부르기 (Class.getMethod, Method.invoke,
                     Constructor.newInstance), 필드 읽고 쓰기의 밑
    strings.rs       String·StringBuilder·StringBuffer의 메서드, 글자 인코딩, System.arraycopy
    format.rs        서식 문자열 해석 (String.format, printf)
    files.rs         앱이 보는 경로를 이 컴퓨터의 폴더로 잇기, 파일 읽고 쓰기
    intrinsics.rs    가져온 클래스의 메서드 중 Rust로 대신 구현하는 것 (Math, Character 등의 네이티브)
    bigint.rs        큰 수 계산: AOSP의 BigInteger·BigDecimal 밑에서 실제 셈을 하는 곳
    regex.rs         정규식: 자바식 문법을 옮기고 찾는 일을 하는 곳 (자바 쪽은 Pattern·Matcher)
    serial.rs        객체를 통째로 저장하고 되살리기 (ObjectOutputStream·ObjectInputStream의 밑)
    annot.rs         주석을 읽는 리플렉션, 동적 대리 객체(Proxy), 제네릭 서명
    core/core.dex    AOSP에서 가져온 자바 기본 부품을 변환한 것. 실행 파일에 담긴다 (커밋됨)
    core/nested/     Rust로 구현한 클래스 안에 든 클래스의 자바 껍데기 (`ViewGroup.LayoutParams`,
                     `View.OnLongClickListener` 등). 안쪽 클래스만 core.dex에 들어간다
    core/java/       AOSP 것을 쓸 수 없어 메아리가 자바로 직접 쓴 부품. core.dex에 함께 들어간다.
                     안드로이드 부품 가운데 자바로 쓰는 편이 쉬운 것도 여기 있다 (android/:
                     Bundle, Handler, Message, Looper, Intent, MotionEvent, KeyEvent,
                     SurfaceView, Display, SharedPreferences, SensorManager,
                     app/의 Dialog·AlertDialog, widget/Toast, preference/의 설정 화면,
                     graphics/의 Canvas·Bitmap·Path·Paint·Rect·RectF·Color 등,
                     widget/의 목록(ListView·ArrayAdapter·Spinner)·켜고 끄는 단추·
                     ImageView·SeekBar, graphics/drawable/, view/의 메뉴·LayoutInflater,
                     os/AsyncTask, content/의 클립보드 등.
                     java/lang/Thread도 여기 있다.
                     dev/meari/android/: 그 구현과, 런타임에 묻는 창구 Host.
                     dev/meari/runtime/: 자바 기본 부품의 도우미 (요즘 자바 메서드 Newer, 리플렉션의
                     ClassMore 등). Rust로 구현한 클래스에 덧붙이는 메서드는 `…More` 클래스에 있다)
    android/         Context(저장 폴더, 리소스, 설정 저장소), Resources, Activity, Log
      views.rs         뷰 클래스들: View, ViewGroup, LinearLayout, FrameLayout, TableLayout,
                       TableRow, RelativeLayout, ScrollView, TextView, Button, EditText
      edit.rs          입력창(EditText): 글자 넣고 지우기, 커서, 바뀐 것 알리기, 그리기
      inflate.rs       화면 XML(res/layout)을 읽어 뷰 만들기, XML 속성 적용
      parts.rs         자바로 쓴 부품이 런타임에 묻는 것: 앱 안의 파일과 그림(PNG), XML로 된
                       그릴 것(도형 등), 메뉴 XML, 값 묶음(TypedArray), 테마 값, 클립보드, 그리고
                       Context·Resources·Activity의 나머지 메서드
      sound.rs         자바로 쓴 소리 부품이 런타임의 믹서에 묻는 창구
      db.rs            자바로 쓴 데이터베이스 부품이 SQLite에 묻는 창구
      html.rs          웹 화면(WebView)을 위해 HTML을 문단들로 풀기
      xml.rs           앱의 XML 리소스를 자바에 내주기: 속성 묶음(AttributeSet)의 메서드,
                       XML 파일을 요소의 차례로 펴기 (Resources.getXml의 밑)
      graphics.rs      앱이 직접 그리는 길: Canvas·Bitmap·Path의 Rust 구현, SurfaceView의
                       그릴 곳, onDraw 부르기
      ui.rs            뷰 트리의 측정·배치, 그리기, 눌린 뷰·키 받을 뷰 찾기
      shaped.rs        뷰의 모양 값(옮기기·늘이기·돌리기·비침)을 그리기에 입히는 캔버스
      screens.rs       화면(Activity) 쌓기와 생명주기, 다른 화면 열고 닫기, 터치·키·휠 전달,
                       화면 위에 뜨는 대화 상자와 잠깐 뜨는 알림(Toast)
    canvas.rs        Canvas 트레이트(그리기 인터페이스) + 기록용 HeadlessCanvas
    audio.rs         소리: 앱이 내는 소리들을 하나로 섞기(Mixer), 소리 파일(WAV·Ogg) 풀기
    pixmap.rs        점으로 된 그림(Pixmap)과 그 위에 도형 그리기. 앱이 직접 그리는 것은
                     모두 여기서 점 단위로 그려진다
    survey.rs        앱을 실행하지 않고, 앱이 쓰는 기능 가운데 메아리에 없는 것 찾기
    icon.rs          앱을 실행하지 않고 APK에서 앱 아이콘 꺼내기
    app.rs           App: APK를 열어 실행. 플레이어는 render, touch·key·text(입력), tick(앱의
                     스레드와 예약된 일 돌리기)을 부른다
  meari-player/    실행 파일 둘                                  (있음)
    main.rs          `meari`: 명령줄 (manifest, resources, dex, check, run, register, unregister)
    bin/meariw.rs    `meariw`: .apk 더블클릭이 부르는 프로그램. 콘솔 없이 창만 띄움.
                     파일 없이 실행하면 관리 창
    win32.rs         윈도우 창: GDI로 그리는 Canvas, 마우스·키보드 전달, 앱에 차례 주기,
                     오류 알림 상자
    input.rs         윈도우 키 번호 ↔ 안드로이드 키 번호
    assoc.rs         .apk 파일 연결 등록·해제 (현재 사용자의 레지스트리)
    clipboard.rs     윈도우의 클립보드를 앱에 잇기
    speaker.rs       앱의 소리를 윈도우의 스피커로 내보내기 (waveOut)
    tray.rs          앱의 알림을 윈도우의 알림으로 띄우기 (작업 표시줄 알림 영역의 아이콘과 말풍선)
    journal.rs       앱 실행 기록 (앱 창이 적고 관리 창이 읽는다)
    shortcut.rs      앱을 윈도우의 시작 메뉴에 넣고 빼기, 아이콘 파일(.ico) 만들기
    manager/         관리 창
      mod.rs           Manager: 앱 목록, 시작·끄기, 누른 것 처리
      library.rs       기억해 둔 앱 목록과 설정
      view.rs          화면: 상태(Model) → 도형과 누를 자리(Scene). 윈도우 코드 없음
      raster.rs        도형을 점들에 직접 그리기 (가장자리를 매끄럽게)
      window.rs        윈도우 창: 도형·글자 그리기, 클릭·끌어다 놓기·파일 고르기
  meari-link/      메아리 링크                                   (나중에)
testapps/hello/    테스트 앱 자바 소스와 build.sh
testapps/counter/  파일 저장 테스트 앱 (누른 횟수를 저장해 두고 다시 켜면 이어서 센다)
testapps/memo/     글자 입력 테스트 앱 (한 줄·숫자·여러 줄 입력창, 글자 수 세기, Enter로 적기)
testapps/web/      웹 화면 테스트 앱 (앱 안의 문서를 WebView로 보여 주고, 링크로 오가고,
                   앱만의 주소를 가로챈다. assets의 문서와 그림은 직접 만든 것)
testapps/camera/   "켜지지 않는 앱"의 본보기 (메아리에 없는 카메라를 쓴다. 관리 창과
                   `meari check`가 그 까닭을 보여 주는지 확인하는 데 쓴다)
testapps/label/    리소스 테스트 앱 (앱 이름·글자·색을 리소스 번호로 꺼낸다)
testapps/menu/     화면 XML 테스트 앱 (화면을 res/layout/main.xml로 만들고, 설정 저장소를 쓴다)
testapps/draw/     직접 그리기 테스트 앱 (onDraw로 그리는 뷰와, Canvas를 빌려 그리는 SurfaceView)
testapps/motion/   스레드·입력 테스트 앱 (스레드가 공을 굴리고, Handler가 1초마다 글자를 바꾸고,
                   터치·방향키를 받고, 두 번째 화면을 열었다 닫는다)
testapps/settings/ 대화 상자·설정 화면 테스트 앱 (AlertDialog, Toast, PreferenceActivity,
                   RelativeLayout, ScrollView, XML의 onClick)
testapps/widgets/  부품 테스트 앱 (목록, 켜고 끄는 단추, 막대, 고르는 상자, 그림, 도형 바탕,
                   스타일, 옵션 메뉴, 클립보드, AsyncTask, 앱 클래스)
testapps/sound/    소리 테스트 앱 (신호음, 효과음, 소리 파일, 스레드가 흘려보내는 소리, 벨소리,
                   소리 크기. res/raw의 소리 파일 둘은 직접 만든 것)
testapps/stack/    격자·저장 테스트 앱 (쌓아 두고 셈하는 계산기: 격자 배치, 앱이 정하는 크기,
                   가로로 밀어 보기, 큰 수 계산, 정규식, 닫을 때 상태를 통째로 저장)
testapps/ledger/   데이터베이스 테스트 앱 (장부: 줄을 넣고 고치고 지우고, 묶어 넣었다 되돌린다)
testapps/diary/    날짜·JSON·격자 목록 테스트 앱 (일지: JSON으로 읽은 항목을 격자에 늘어놓고, 날짜와
                   돈을 서식에 맞춰 쓰고, 바뀐 것을 JSON 파일로 저장한다)
testapps/pages/    화면 조각 테스트 앱 (XML에 적은 조각, 넣고 바꾸고 되돌리기, 대화 상자 조각,
                   조각의 메뉴와 결과 받기, 화면 XML의 include·merge)
testapps/edges/    창 가장자리·그리기 직전 알림 테스트 앱 (창 가장자리 알림, 자리 잡음·그리기 직전
                   알림, 글꼴 치수, 진동. stubs/는 컴파일할 때만 쓰는 새 API의 껍데기)
testapps/extras/   자잘한 부품 테스트 앱 (권한 묻기, 거꾸로 세는 타이머, 숫자 고르기, 안드로이드 자체의
                   색, Base64, 어댑터를 쓰는 대화 상자, `<view class>`)
testapps/alarm/    알림·알람 테스트 앱 (알림 띄우고 거두기, 알람 한 번·되풀이, 서비스 켜고 잇기,
                   방송 보내고 받기. stubs/는 컴파일할 때만 쓰는 새 API의 껍데기)
testapps/interp/   해석기 검사용 자바 프로그램(Cases.java)과 build.sh
testapps/corelib/  자바 기본 부품 검사용 자바 프로그램(Cases.java)과 build.sh
third_party/aosp-libcore/  AOSP 6.0.1에서 가져온 자바 소스(src/, 원본 그대로), NOTICE,
                   add.sh(파일 가져오기), build.sh(core.dex 만들기), README.md
tests/fixtures/    빌드된 hello.apk, counter.apk, memo.apk, label.apk, menu.apk, draw.apk, motion.apk, settings.apk, widgets.apk, sound.apk, stack.apk, ledger.apk, diary.apk, pages.apk, edges.apk, extras.apk, alarm.apk, web.apk, camera.apk, interp*.dex, corelib.dex, *.expected.txt (커밋됨)
docs/THIRD-PARTY.md  외부 코드·도구 라이선스 기록
```

## 명령
```
cargo test                                   # 전체 테스트
cargo clippy --all-targets -- -D warnings    # 린트 (CI에서 경고는 실패)
cargo fmt                                    # 포맷
cargo run -- manifest tests/fixtures/hello.apk
cargo run -- resources tests/fixtures/label.apk    # 리소스(글자·색·파일) 목록
cargo run -- resources tests/fixtures/label.apk 0x7f020001   # 리소스 하나의 조건별 값 (고칠 때)
cargo run -- xml tests/fixtures/menu.apk res/layout/main.xml   # 화면 XML을 글로
cargo run -- dex tests/fixtures/hello.apk --code   # 명령어까지
cargo run -- check tests/fixtures/camera.apk       # 앱이 쓰는 기능 가운데 메아리에 없는 것 (--all: 자세히)
cargo run -- run tests/fixtures/hello.apk                  # 창을 띄운다 (윈도우)
cargo run -- run tests/fixtures/hello.apk --click 200,45   # 클릭하고 화면 내용을 글로 출력한 뒤 끝냄
cargo run -- run tests/fixtures/hello.apk --headless       # 창 없이 화면 내용만 출력
cargo run -- run tests/fixtures/counter.apk --click 200,45 # 두 번 실행하면 숫자가 이어진다 (파일 저장)
cargo run -- run tests/fixtures/motion.apk --headless --wait 5000 --keydown left --keyup left
                                                           # 시간을 흘려보내고(밀리초) 키를 누르고 뗀다.
                                                           # --wait가 있으면 진짜로 기다리지 않는다
cargo run -- run tests/fixtures/motion.apk --headless --wait 60000 --memory
                                                           # 끝낼 때 객체 수와 쓰레기 수집 횟수를 출력
cargo run -- run tests/fixtures/settings.apk --headless --click 240,335 --wheel 100,100,5 --drag 100,300,100,100
                                                           # 휠을 굴리고(칸 수, 양수면 아래로), 누른 채 끌고 가서 뗀다
cargo run -- run tests/fixtures/memo.apk --headless --type "안녕" --keydown backspace --keydown enter
                                                           # 글자를 치고, 지우고, Enter를 누른다
cargo run -- run tests/fixtures/alarm.apk --headless --click 240,120 --notification
                                                           # 앱이 띄운 알림을 누른다 (알림은 화면 내용 뒤에 출력된다)
cargo run -- run tests/fixtures/stack.apk --headless --size 360x640
                                                           # 화면 크기를 정한다 (기본 480x360)
MEARI_GC_STRESS=1 cargo test                 # 쓰레기 수집을 기회마다 돌리며 테스트 (=reuse도 있다)
MEARI_TREE=1 cargo run -- run 앱.apk --headless          # 고칠 때: 그릴 때마다 쌓인 화면과 뷰들의 클래스·자리, 읽은 XML 파일을 표준 오류에 적는다
MEARI_SPIN=1 cargo run -- run 앱.apk --headless          # 고칠 때: 끝나지 않는 앱이 어디서 도는지 표준 오류에 적는다
cargo build && target\debug\meariw                        # 관리 창 (윈도우). `meari manager`도 같다
cargo build && target\debug\meari register                 # .apk 더블클릭 등록 (윈도우)
target\debug\meari unregister                              # 등록 해제
target\debug\meari pin tests\fixtures\stack.apk            # 앱을 시작 메뉴에 넣기 (unpin: 빼기)
cargo run -- icon tests/fixtures/stack.apk icon.png        # 앱 아이콘을 PNG 파일로 꺼내기
```
테스트 앱을 고쳤을 때만 `testapps/hello/build.sh`로 hello.apk를 다시 만든다 (`testapps/counter`, `testapps/memo`, `testapps/label`, `testapps/menu`, `testapps/draw`, `testapps/motion`, `testapps/settings`, `testapps/widgets`, `testapps/sound`, `testapps/web`도 같다)
(필요한 도구는 스크립트 머리말 참고). `testapps/interp/build.sh`도 같다: Cases.java를
고쳤을 때만 돌리며, DEX 둘과 함께 진짜 자바에서 돌린 기대 결과도 다시 만든다.

## 1단계 목표
직접 만든 "안녕" 버튼 앱을 윈도우 창에 띄우고, 누르면 글자가 바뀌게 한다.
테스트 앱: 순수 자바, AndroidX·XML 레이아웃 없이 코드로 화면 구성.

| 단계 | 내용 | 완료 확인 | 상태 |
|---|---|---|---|
| 0 | 워크스페이스, CI, 테스트 앱과 hello.apk | CI 통과 | 완료 |
| 1 | zip 열기, 바이너리 매니페스트에서 시작 Activity 찾기 | `meari manifest hello.apk` | 완료 |
| 2 | classes.dex 파싱 | `meari dex hello.apk`가 클래스·메서드 목록 출력 | 완료 |
| 3 | `Executor` 트레이트와 해석기 (hello.apk가 쓰는 명령어 17종만) | 미지원 명령어는 이름을 찍고 중단 | 완료 |
| 4 | `Object`, `String`, `StringBuilder` 등 자바 기본 클래스 | 미구현 메서드는 `클래스->메서드`를 담은 오류로 멈춤 | 완료 |
| 5 | `Activity`, `TextView`, `Button`, `OnClickListener` | 헤드리스 테스트: onCreate → 클릭 → 글자 변경 | 완료 |
| 6 | Win32 창, 그리기, 클릭을 onClick으로 전달 | `meari run hello.apk` | 완료 |

완료 기준: `meari run hello.apk`로 창이 뜨고 버튼이 동작한다.

1단계는 끝났다. 창 코드는 세 가지로 확인했다.
- 윈도우 CI: `crates/meari-player/tests/cli.rs`가 `run --click`으로 진짜 창을 만들어
  GDI로 그리고 마우스 메시지를 보낸 뒤 화면 내용을 검사한다.
- 리눅스의 Wine: 창이 뜨고 실제 마우스 클릭으로 글자가 바뀌는 것을 화면 캡처로
  확인했다 (`docs/screenshots/hello.png`).
- 실제 윈도우 PC에서 사람이 직접 눌러 보는 확인은 아직 하지 않았다.

### 리눅스에서 창 코드 확인하기 (Wine)
```
apt-get install -y wine64 gcc-mingw-w64-x86-64 xvfb xdotool fonts-nanum imagemagick
rustup target add x86_64-pc-windows-gnu
cargo build --target x86_64-pc-windows-gnu -p meari-player
# 윈도우용 테스트(창, 레지스트리)도 Wine으로 돌릴 수 있다: 아래 env -i … wine 줄을
# 스크립트로 만들어 CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER에 지정하고
# cargo test --target x86_64-pc-windows-gnu -p meari-player
Xvfb :99 -screen 0 1024x768x24 &
env -i HOME=/root PATH=/usr/bin:/bin WINEPREFIX=/tmp/wine DISPLAY=:99 WINEDEBUG=-all \
    wine target/x86_64-pc-windows-gnu/debug/meari.exe run tests/fixtures/hello.apk
```
- `env -i`로 환경 변수를 비워야 한다. 클라우드 세션의 환경 변수가 있으면 Wine이
  `free(): invalid pointer`로 죽는다.
- Wine에는 맑은 고딕이 없어 한글이 네모로 나온다. NanumGothic.ttf를
  `$WINEPREFIX/drive_c/windows/Fonts/`에 복사하고
  `wine reg add 'HKCU\Software\Wine\Fonts\Replacements' /v 'Malgun Gothic' /d NanumGothic /f`.
- 클릭은 `xdotool mousemove X Y click 1`, 캡처는 `import -window root out.png`.

## 1단계에서 하지 않는 것
ARM 번역, .so 로딩, OpenGL ES, 구글 플레이 서비스, 게임 호환, 최적화

## 1단계 이후

### 호환성: 해석기 완성 (완료)
- Dalvik 명령어를 모두 실행한다 (메서드 핸들 넷 제외). 분기·반복·switch, long·double,
  배열(다차원 포함), static 필드와 정적 초기화, 자바 예외(try/catch/finally),
  인터페이스의 default·static 메서드, enum, 람다(D8이 클래스로 바꿔 놓은 것).
- 런타임이 스스로 내는 오류(null 사용, 0으로 나누기, 배열 범위, 잘못된 형변환, 너무
  깊은 호출 등)는 자바 예외로 던져져 앱이 catch할 수 있다. 런타임의 한계나 잘못된
  바이트코드는 자바 예외가 아닌 오류(`ErrorKind`의 나머지)로, 앱이 받지 못하고 멈춘다.
- 확인 방법: `testapps/interp/Cases.java`의 검사 44개를 진짜 자바(JVM)에서 돌린 결과와
  메아리에서 돌린 결과를 비교한다 (`crates/meari-runtime/tests/interp.rs`). 같은
  프로그램을 D8의 배포 방식과 디버그 방식으로 각각 변환해 둘 다 돌린다. 자바 컴파일러가
  내놓지 않는 명령어들은 `exec/interp.rs`의 단위 테스트가 손으로 짠 바이트코드로 확인한다.
- 다음 후보였던 리소스와 XML 레이아웃 읽기, 쓰레기 수집은 아래에서 했다.

### 통합: `.apk` 더블클릭 실행 (완료)
- `meari register`가 현재 사용자의 레지스트리에 파일 연결을 쓴다 (관리자 권한 불필요).
  다른 프로그램이 이미 `.apk`의 기본 프로그램이면 덮어쓰지 않고 후보로만 추가한다.
  `meari unregister`는 자기가 만든 것만 지운다.
- 더블클릭은 `meariw.exe "파일.apk"`를 부른다. 콘솔 창이 없고, 오류는 알림 상자로
  보여 준다. 앱마다 프로세스와 창이 따로이고, 작업 표시줄에서도 앱별로 묶인다
  (AppUserModelID).
- 레지스트리 코드의 테스트는 실제 파일 연결을 건드리지 않게 따로 만든 키에서 돈다.
  실제 더블클릭 흐름은 윈도우 CI의 단계가 확인한다 (등록 → `Start-Process hello.apk`
  → 제목이 앱 이름인 창 확인 → 해제).
- Wine에서는 더블클릭 흐름을 확인할 수 없다. Wine이 사용자별 파일 연결
  (`HKCU\Software\Classes`)을 `HKEY_CLASSES_ROOT`에 합쳐 보여 주지 않기 때문이다.
  `meariw.exe 파일.apk`를 직접 실행하는 것은 Wine에서도 된다.
- 윈도우 CI가 릴리스 실행 파일을 `meari-windows-x64` 아티팩트로 올린다.
- 통합에서 남은 것: 설치 프로그램. (알림은 아래 "알림, 알람, 서비스, 방송 받기"에서, 복사·붙여넣기는 아래 "일반 앱을 위한 부품"에서,
  앱 아이콘과 시작 메뉴는 아래 "앱 아이콘과 시작 메뉴"에서 이었다.)

### 통합: 앱 아이콘과 시작 메뉴 (완료)
- 앱 아이콘을 앱을 실행하지 않고 APK에서 꺼낸다 (`meari-runtime`의 `icon.rs`). 읽는 것:
  PNG 아이콘(화면 밀도별로 여러 장이면 가장 큰 것)과, 바탕·앞 그림 두 장으로 된 아이콘
  (`<adaptive-icon>`: 장마다 PNG이거나 색 하나. 가운데 2/3만 잘라 모서리를 둥글게 깎는다).
  선으로 적힌 그림(`<vector>`)으로 된 아이콘은 읽지 못해, 그런 앱은 아이콘이 없는 것으로
  본다. 시험한 F-Droid 앱 8개 가운데 7개의 아이콘이 읽혔다.
- 쓰이는 곳 셋:
  - 앱 창: 창과 작업 표시줄 단추의 아이콘이 앱의 아이콘이 된다 (`Window::set_icon`).
    아이콘이 없는 앱은 윈도우의 기본 아이콘 그대로다.
  - 관리 창: 타일과 작은 창의 목록에 이름 첫 글자 대신 아이콘이 나온다.
  - 시작 메뉴: 아래.
- 시작 메뉴에 넣기: 관리 창의 설정에서 고른 앱의 "시작 메뉴에 넣기"를 켜거나
  `meari pin 파일.apk`. 현재 사용자의 시작 메뉴 폴더 안 "메아리" 폴더에 바로 가기
  (`앱 이름.lnk`)를 만든다 (관리자 권한 불필요). 바로 가기는 `meariw.exe "파일.apk"`를
  가리키고, 아이콘은 APK에서 꺼내 `<저장 폴더>/.meari/icons/<패키지>.ico`에 적어 둔 것이다
  (크기 넷: 16·32·48·256). 빼면 그 바로 가기만 지우고, 폴더가 비면 폴더도 지운다.
  바로 가기 파일은 윈도우의 셸 부품(COM의 ShellLink)이 쓴다 (`shortcut.rs`).
- `meari icon 파일.apk 그림.png`: 아이콘을 PNG로 꺼낸다.
- 확인: 아이콘 파일의 모양과 파일 이름 고르기(어디서나 도는 단위 테스트), 바로 가기를
  만들고 다시 읽어 가리키는 곳을 확인하고 지우기, 창에 아이콘이 붙는지(윈도우 CI와 Wine.
  바로 가기 테스트는 진짜 시작 메뉴가 아닌 임시 폴더에서 돈다). Wine에서 관리 창의 타일에
  아이콘이 나오는 것과 "시작 메뉴에 넣기"를 눌러 바로 가기가 생기고 지워지는 것을 봤다.
- 확인하지 못한 것: 진짜 윈도우의 시작 메뉴와 작업 표시줄에 어떻게 보이는지 (Wine에는
  시작 메뉴 화면이 없고, 이 환경의 창에는 제목 줄이 그려지지 않는다).
- 아직 없는 것: 선으로 적힌 아이콘, 바로 가기와 앱 창을 작업 표시줄에서 한 단추로 묶기
  (바로 가기에 AppUserModelID를 적어야 한다), APK 파일을 옮기거나 지웠을 때 바로 가기
  고치기, 탐색기에서 `.apk` 파일 자체의 아이콘을 앱 아이콘으로 보이기, 바탕 화면 바로 가기.

### 통합: 관리 창 (완료)
- `meariw`를 파일 없이 실행하면(또는 `meari manager`) 뜬다. 모양은 사용자가 만든 디자인
  ("밤 산": 큰 창 1120×700과 작은 창 420×700)을 따른다. 고른 앱이 실행 중이면 달이
  켜지고 고리가 퍼진다. 캡처는 `docs/screenshots/manager*.png`.
- 앱은 관리 창 안에서 돌지 않는다. "시작"은 `meariw --managed --size WxH 파일.apk`를
  따로 띄우고(앱마다 자기 창), "끄기"는 그 프로그램을 끝낸다. 관리 창을 닫아도 앱은 남는다.
- 앱 목록과 설정은 `<저장 폴더>/.meari/library.txt`에 적는다. "앱 넣기"(파일 고르기),
  창에 끌어다 놓기, 그리고 더블클릭으로 앱을 열 때 목록에 들어간다.
- 앱 창은 한 일을 `<저장 폴더>/.meari/logs/<패키지>.log`에 적는다 (`journal.rs`). 관리
  창의 "기록"이 이것을 보여 주고, 메아리에 없는 기능 때문에 멈춘 앱은 "켜지지 않음"과
  함께 그 기능의 이름을 "빠진 기능"에 보여 준다. 지금은 없는 기능을 처음 만나면 앱이
  멈추므로 목록은 한 개씩만 나온다.
- 설정: 앱 창 크기(네 가지), `.apk` 더블클릭 연결 켜고 끄기, 앱의 저장 폴더 열기,
  목록에서 빼기. 디자인에 있던 "실행기 고르기"와 "명령어까지 기록"은 그런 기능이 아직
  없어서 넣지 않았다.
- 그리기: 도형은 `raster.rs`가 직접 그린다 (GDI+는 Wine에서 가장자리가 거칠다). 글자는
  GDI(맑은 고딕, 기능 이름은 Consolas). 디자인의 글꼴(Black Han Sans 등)은 쓰지 않는다.
- 확인: 화면 배치·누를 자리·도형 그리기는 어디서나 도는 단위 테스트, 진짜 창으로 앱을
  넣고 시작하고 끄는 흐름은 `crates/meari-player/tests/manager.rs` (윈도우 CI와 Wine).
- 아직 없는 것: 키보드로 다루기, 목록 스크롤(창에
  들어가는 만큼만 보임), 고해상도 대응, 더블클릭으로 연 앱의 "실행 중" 표시(관리 창이
  직접 시작한 앱만 안다), 관리 창 하나만 뜨게 하기. (앱 아이콘과 시작 메뉴는 그 뒤에 됐다.)

### 호환성: 자바 기본 부품 가져오기 (숫자·컬렉션·문자열·스트림 완료)
- AOSP 6.0.1(libcore, 태그 `android-6.0.1_r81`)의 자바 소스 120개(그 뒤 137개)를 고치지 않고 가져와
  `core.dex`로 변환했다. 런타임이 시작할 때 올리고, 클래스는 처음 쓰일 때 준비된다.
  - 숫자: `Integer`, `Long`, `Short`, `Byte`, `Character`, `Boolean`, `Float`, `Double`,
    `Number`, `Math`
  - 컬렉션: `ArrayList`, `LinkedList`, `ArrayDeque`, `HashMap`, `LinkedHashMap`, `TreeMap`,
    `HashSet`, `LinkedHashSet`, `TreeSet`, `Arrays`, `Collections`, `Objects`, `Random`과
    그 부모·인터페이스(`List`, `Map`, `Iterator`, `Comparable` 등), 정렬(`TimSort` 등)
  - 입출력(메모리 안에서): `InputStream`·`OutputStream`과 `ByteArray*`, `Buffered*`,
    `Filter*`, `Data*`, `PushbackInputStream`, `Reader`·`Writer`와 `String*`, `Buffered*`,
    `CharArray*`, `PrintStream`, `PrintWriter`, 관련 예외
- 가져온 부품과 직접 만든 부품의 경계: 문자열·예외의 뿌리·`System`처럼 런타임 안쪽과
  맞닿은 것은 Rust로 직접 구현하고(`java.rs`, `strings.rs`, `format.rs`), 그 위의 것은
  AOSP 코드를 그대로 쓴다. 가져온 클래스의 네이티브 메서드와, 우리에게 없는 부품에
  기대는 메서드는 `Runtime::register_intrinsic`으로 Rust 구현을 끼운다(`intrinsics.rs`).
  끼우지 않은 네이티브 메서드는 이름을 담은 오류로 멈춘다.
- AOSP 코드가 기계어 라이브러리(ICU, Unsafe)에 기대어 쓸 수 없는 클래스는 공개된 API
  설명에 맞춰 직접 쓴다: Rust로(서식 문자열, 실수 표기) 또는 자바로(`core/java/`의
  `InputStreamReader`, `OutputStreamWriter`, `Thread`). 안드로이드 6.0 뒤에 생긴
  기능(`Optional`, 스트림, `java.time` 등)도 원본이 GPL 계열이라 필요할 때 직접 쓴다.
- 같은 이름의 클래스가 `core.dex`와 Rust 양쪽에 있으면 런타임을 만들 때 오류가 난다.
- `System.out`·`System.err`은 이 프로그램의 표준 출력·표준 오류로 나간다. 테스트는
  `Runtime::capture_console`로 모아서 본다. `String.split`은 구분자가 평범한 글자이면 AOSP의
  빠른 경로로, 아니면 정규식으로 나눈다. 서식(`String.format`, `printf`)은 언어 설정과 무관하게 영어식
  숫자 표기이고, 반올림은 요즘 자바(OpenJDK)와 같게 맞췄다.
- 확인 방법: `testapps/corelib/Cases.java`의 검사 64개를 진짜 자바에서 돌린 결과와
  비교한다 (`crates/meari-runtime/tests/corelib.rs`). 구현마다 달라도 되는 동작
  (`HashMap`의 순서, `skip`이 건너뛰는 양)에는 검사가 기대지 않게 썼다.
- 파일을 더하는 방법은 `third_party/aosp-libcore/README.md`.
- 그 뒤 큰 수(`BigInteger`·`BigDecimal`), 정규식, 객체 저장을 더했다 (아래 "큰 수, 정규식,
  객체 저장, 격자 배치"). 가져온 파일은 137개가 됐다.
- 그 뒤 날짜·숫자 서식과 JSON을 더했다 (아래 "날짜, JSON, 격자 목록"). 가져온 파일은 159개가 됐다.

### 다른 앱으로 넓히기 (조사함)
- `meari check <apk>`: 앱을 실행하지 않고, 앱의 코드가 가리키는 바깥 클래스·메서드·필드와
  화면 XML의 뷰를 하나씩 런타임에서 찾아봐서 없는 것을 모두 알려 준다 (`survey.rs`).
  실행하면 처음 막힌 곳 하나만 알 수 있는 것과 달리 한꺼번에 나온다. 한계: 앱에 들어만
  있고 실행되지 않는 코드가 쓰는 것도 세고, "있다"가 "제대로 동작한다"는 뜻은 아니다
  (받기만 하고 하는 일이 없는 것 포함). XML의 속성과 `res/xml`(설정 화면)은 보지 않는다.
- 2027-01-01에 F-Droid의 작은 앱 7개(AndroidX·기계어 부품 없는 것)를 조사한 결과.
  숫자는 앱이 쓰는 바깥 클래스 가운데 없는 수 / 쓰는 수.

| 앱 | 없는 클래스 | 막는 것 |
|---|---|---|
| Expression Evaluator (`dudeofx.eval`) | 5/16 | 입력창(EditText), ListView·ArrayAdapter, Hashtable |
| Simple Chess Clock (`com.chessclock.android`) | 11/32 | 대화 상자, 설정 화면, RelativeLayout, ScrollView, 벨소리 |
| Patolli (`ru.henridellal.patolli`) | 11/45 | 대화 상자, Toast, RelativeLayout, ImageView, 입력창, AsyncTask |
| Page (`com.page.bizzle`) | 15/31 | 입력창, 옵션 메뉴, Toast, Timer, SeekBar, 클립보드 |
| Bouncy (`io.github.ebraminio.bouncy`) | 15/43 | RuntimeShader(안드로이드 13의 셰이더), 소리(AudioTrack), 제스처 |
| RPN (`com.ath0.rpn`) | 24/54 | BigDecimal, GridLayout, 대화 상자, 옵션 메뉴, 클립보드, 직렬화 |
| Giant Stopwatch (`omegacentauri.mobi.simplestopwatch`) | 51/101 | 위의 거의 전부와 소리, 음성 |

- 여러 앱이 함께 찾는 것 (앱 수): 대화 상자 `AlertDialog`(4), 입력창 `EditText`(4),
  옵션 메뉴 `Menu`(4, Dodge 포함), `Toast`(4), 설정 화면 `PreferenceActivity`(3, Dodge 포함),
  `RelativeLayout`(3), `ScrollView`(2), `ImageView`(2), `Timer`(2), 클립보드(2), `Build.VERSION`(2).

- 그 뒤 "일반 앱을 위한 부품"까지 만들고 나서 다시 조사한 결과 (없는 클래스 / 쓰는 클래스):
  Expression Evaluator 0/15, Simple Chess Clock 0/30, Patolli 0/44, Page 0/29 (이 넷은
  실제로 동작한다), Dodge 1/69 (사진 고르기의 `ContentResolver`), RPN 8/51 (`BigDecimal`·
  `BigInteger`, `GridLayout`, `HorizontalScrollView`, 직렬화), Bouncy 11/43 (`RuntimeShader`,
  소리, 제스처), Giant Stopwatch 18/96 (소리, 음성, 날짜 서식, 제스처, 글자 꾸미기).

- 그 뒤 대화 상자·설정 화면을 만들고 나서: Simple Chess Clock은 없는 것이 0/30이 되어
  실제로 동작한다 (아래 "대화 상자와 설정 화면"). 조사는 앱이 자기 클래스를 거쳐 부른
  물려받은 메서드(`this.showDialog(…)` 등)도 보게 고쳤다.

- 그 뒤 큰 수·정규식·객체 저장·격자 배치를 만들고 나서: RPN은 없는 것이 0/51이 되어
  실제로 동작한다 (아래 "큰 수, 정규식, 객체 저장, 격자 배치").

- 2027-01-01에 F-Droid의 작은 앱 11개를 더 조사했다 (150KB 이하, 화면이 있는 앱 가운데
  고른 것. 저장소에 넣지 않는다). 셋은 빠진 것이 작아 바로 메웠고 실제로 동작한다:
  - DadosD (`com.tmendes.dadosd`): 단추를 누르면 시험용 번호를 만들어 보여 주고 복사한다.
  - PhoneFoneFun (`com.quaap.phonefonefun`): 아이용 장난감 전화기. 숫자 단추가 눌리고
    신호음이 난다. 말하기(글 읽어 주기)는 없어서 조용하다.
  - Worm (`S.N.A.K.E`): 끌면 선이 따라 그려진다.
  이때 메운 것: `Locale`(이름만 담는다. 직접 썼다), `Color.HSVToColor`·`colorToHSV`,
  `Paint.Cap`·`Join`(받기만 한다), `ActionBar`(없다고 답한다), `WindowInsets`(모두 0),
  `Window.getDecorView`, `TextView.setMovementMethod`(받기만 한다), `View.onLayout`,
  화면 XML의 "시작·끝" 속성(`layout_alignParentStart`, `paddingEnd` 등. 왼쪽·오른쪽으로 읽는다).
- 나머지 여덟 (없는 클래스 / 쓰는 클래스, 막는 것):

| 앱 | 없는 클래스 | 막는 것 |
|---|---|---|
| Noir Gym (`com.noirgym.app`) | 5/10 | 화면 전체가 WebView (메아리에 없다) |
| Scribe4 (`eu.veldsoft.scribe4`) | 8/76 | `GridView`·`SimpleAdapter`, 도움말의 WebView, `EnumMap`, `Class.forName` |
| Signboard (`com.veszelovszki.signboard`) | 10/62 | `ViewTreeObserver`, `TextPaint`·글꼴 치수, `org.json` |
| Box Breathing (`dev.cosmoslab.boxbreathing`) | 15/76 | 알림·서비스(`Notification`, `Service`), 진동, `ByteBuffer` |
| Ethic Notes (`org.jpi59.ethicnotes`) | 15/75 | 데이터베이스(SQLite), 날짜(`Date`·`SimpleDateFormat`), `org.json` |
| Geological Time Scale (`org.tengel.timescale`) | 15/63 | XML 읽기(`org.w3c.dom`), `ContentProvider`, `DecimalFormat`, WebView |
| Minos (`de.tcrass.minos`) | 28/97 | `Fragment`(AndroidX 포함), 애니메이션, `java.util.concurrent`, 리플렉션 |
| Cat Hunt (`io.github.xtratter.cathunt`) | 29/126 | 애니메이션(`ValueAnimator`), 색의 흐름(`Shader`), 안드로이드 12의 그리기 부품 |

- 여러 앱이 함께 찾는 것 (이번 여덟 가운데 앱 수): WebView(4), `ViewTreeObserver`(3),
  `org.json`(2), 날짜·숫자 서식(`java.text`, 2), 진동(3), 데이터베이스·`ContentResolver`(2),
  `java.util.concurrent`·`java.nio`(3), 창 가장자리 알림(`OnApplyWindowInsetsListener`, 3).
  다음에 넓힌다면 `org.json`·날짜·`ViewTreeObserver`·`GridView`가 값이 싸고, WebView·
  데이터베이스·`Fragment`는 큰 일이다.
- 그 뒤 데이터베이스·화면 조각·웹 화면(글 위주)을 만들고 나서 다시 조사한 결과 (없는 클래스 /
  쓰는 클래스): Noir Gym 1/10 (켜지기는 하지만 화면 전체가 스크립트로 된 웹 페이지라 내용이
  나오지 않는다), Scribe4 6/76, Signboard 10/62, Ethic Notes 11/75, Geological Time Scale 12/63,
  Box Breathing 15/76, Minos 24/97, Cat Hunt 29/126. 이제 여럿이 함께 찾는 것은 날짜·숫자
  서식(`java.text`), `org.json`, `ViewTreeObserver`, 진동, `java.util.concurrent`·`java.nio`다.
- 그 뒤 날짜·JSON·격자 목록을 만들고 나서: Scribe4는 없는 것이 0/75가 되어 실제로 동작한다
  (아래 "날짜, JSON, 격자 목록"). Ethic Notes 6/75 (창 가장자리 알림, 진동, `ContentResolver`,
  `StandardCharsets`), Signboard 9/62 (`ViewTreeObserver`, `TextPaint`·글꼴 치수), Geological
  Time Scale 11/63 (`ContentProvider`, XML 읽기). 이제 여럿이 함께 찾는 것은 창 가장자리 알림
  (`OnApplyWindowInsetsListener`), `ViewTreeObserver`, 진동, `java.util.concurrent`·`java.nio`다.
- 그 뒤 창 가장자리 알림·`ViewTreeObserver`·글꼴 치수·진동을 만들고 나서: Ethic Notes(0/74)와
  Signboard(0/60)가 실제로 동작한다 (아래 "창 가장자리, 그리기 직전 알림, 글꼴 치수, 진동").
  Noir Gym 0/10 (켜지지만 여전히 내용이 나오지 않는다), Geological Time Scale 8/62, Box
  Breathing 12/75 (알림·서비스, `PowerManager`, `ByteBuffer`), Cat Hunt 23/125, Minos 24/97.

- 2027-01-02에 F-Droid의 작은 앱 25개를 더 조사했다 (260KB 이하, 기계어 부품 없는 것, 화면이
  있는 종류: 게임·시계·메모·계산 등. 저장소에 넣지 않는다). 앱이 쓰는 바깥 클래스 가운데 없는
  것이 0개인 앱 2, 1개 3, 4~7개 3, 14~66개 13, 88개 이상 4 (뒤의 것들은 AndroidX 없이도 요즘
  API를 넓게 쓴다).
  - 여럿이 함께 찾는 것 (25개 가운데 앱 수): 권한 묻기 `Activity.requestPermissions`(13),
    `PendingIntent`(13), `BroadcastReceiver`(11), 알림 `Notification`·`NotificationManager`·
    `NotificationChannel`(9), `Icon`(9), `Context.getSystemService(Class)`(9), `AlarmManager`(8),
    `Service`(8), `ContentProvider`(8), `Parcelable`(8)·`Parcel`(7), 글자 꾸미기
    `SpannableString`(7), 주석(`java.lang.annotation`, 7), `SecurityException`(7),
    `ContentResolver.query`(6), `java.lang.reflect.Field`(6), `java.util.concurrent`의
    `Executor`(6), `Environment`·`UUID`·`BitSet`·`Base64`·`java.net.URL`(5씩).
  - 값이 싼 것: 권한 묻기("허락됨"이라고 답하기), `getSystemService(Class)`, `SecurityException`,
    주석, `UUID`·`BitSet`·`Base64`, `Environment`, `CountDownTimer`, `NumberPicker`.
    큰 일: 알림·알람·서비스·방송 받기(한 묶음이다), `Parcelable`, 글자 꾸미기,
    `java.util.concurrent`.
  - 거의 다 된 앱을 돌려 본 것: Hayago(`com.biotstoiq.hayago`, 바둑 시계)는 화면이 뜬다
    (`NumberPicker`가 없어 설정은 안 될 것이다. 단추의 기호 셋이 네모로 나온다). VitoshaPokerOdds
    (`eu.veldsoft.vitosha.poker.odds`)는 첫 화면의 그림이 뜬다 (그 뒤는 보지 않았다).
    Block'Buster(`org.asafonov.blockbuster`)는 없는 클래스가 0개인데 화면이 틀리다: 숨겨져
    있어야 할 것("Game over" 등)까지 한꺼번에 보이고 "Start"를 눌러도 바뀌지 않는다. 화면
    전체가 스크립트로 된 웹 페이지인 앱이라서다 (메아리의 WebView는 스크립트를 돌리지 않는다).
    FS Assist는 `requestPermissions`에서, Balance the Ball은 리소스 번호
    `0x7f010001`(안드로이드 자체의 색을 가리키는 색)을 찾지 못해 멈춘다.
- 그 뒤 값싼 것 한 묶음을 만들고 나서 (아래 "자잘한 부품 한 묶음"): 25개 가운데 없는 클래스가
  0개인 앱이 5 (Hayago, Balance the Ball, FS Assistant, VitoshaPokerOdds, Block'Buster),
  Numeric riddle generator 2/31 (`java.util.zip`), AdNihilation 4/42 (글자 꾸미기,
  `PorterDuffXfermode`, `reflect.Field`), Unix Clock 4/8 (홈 화면 위젯), 나머지는 14개 이상.

- 그 뒤 알림·알람·서비스·방송 받기를 만들고 나서 (아래 "알림, 알람, 서비스, 방송 받기"):
  Box Breathing 0/75 (실제로 동작한다), Sleep Timer(`fr.smarquis.sleeptimer`) 3/47 (화면이 없는
  앱이다: 폰의 빠른 설정 단추로만 쓴다. 메아리에서는 열 것이 없다), Keeply 10/93, Clock 31 12/50
  (홈 화면 위젯), 알람 시계·microtimer 26개씩 (`Parcelable`, `ContentProvider`, 글자 꾸미기 등).

- 그 뒤 글자 꾸미기와 그리기·리플렉션의 빈 곳을 메우고 나서 (아래 "글자 일부만 꾸미기, 그리기의
  빈 곳"): AdNihilation(0/42)과 Giant Stopwatch(0/95)가 실제로 동작한다. 받아 둔 44개 가운데
  없는 클래스가 0개인 앱이 21개다. 그다음은 Numeric riddle generator 2/31 (`java.util.zip`),
  Unix Clock 2/8 (홈 화면 위젯), Sleep Timer 3/47 (빠른 설정 단추), Bouncy 6/43 (`RuntimeShader`),
  Geological Time Scale 8/62 (`ContentProvider`, XML 읽기), Keeply 10/93, Clock 31 12/50.

- 2027-01-02에 F-Droid의 작은 앱 53개를 더 받아 돌려 봤다 (큰 것이 1.3MB, 기계어 부품 없는 것,
  화면이 있는 종류. 저장소에 넣지 않는다). 받아 둔 앱은 모두 97개가 됐다.
  - 아래의 것들을 메운 뒤, 53개 가운데 없는 클래스가 0개인 앱 7, 1~9개 10, 10~29개 9, 30개
    이상 27 (뒤의 것들은 거의 AndroidX를 담아 온 앱이다).
  - 16개는 화면 전체가 스크립트로 된 웹 페이지인 앱이다 (`setJavaScriptEnabled`를 쓴다). 없는
    클래스가 적어 보여도 메아리에서는 내용이 나오지 않는다 (Six Shooter, Tuty Fruty Slot, Monly,
    Space Trader Classic, BreakThrough, BG Clock 등). 작은 새 앱일수록 이런 앱이 많다.
  - 빠진 것이 작아 바로 메웠고 실제로 동작하는 앱 (폰 모양 창의 Wine에서 눌러 봤다):
    - SolitaireCG(`net.sourceforge.solitaire_cg`): 메뉴 키 → "Select Game"에서 게임을 고르면
      카드가 깔리고, 더미를 누르면 카드가 넘어오고, 카드를 끌어 옮긴다. 한 판을 끝까지 해 보지는
      않았다. 화면 아래 "^"를 길게 눌러 여는 메뉴(context menu)는 없다.
    - Heading Calculator(`org.debian.eugen.headingcalculator`): 숫자를 넣으면 기수 방향과 속도가
      계산된다.
    - Simple Clipboard Editor(`com.trianguloy.clipboardeditor`): 글을 치면 줄·낱말·글자 수가
      바뀐다. 아래 단추들(알림, 공유 등)은 눌러 보지 않았다.
    - Bad Pixels(`tk.al54.dev.badpixels`): 화면을 밀면 색이 바뀐다. Red Screen
      (`org.vi_server.red_screen`)과 FakeBlankScreen도 켜진다 (화면을 한 색으로 채우는 앱들이다).
    - 전부터 켜지던 것: Guess(숫자 맞히기. 입력창과 단추가 나온다), Acrylic Paint(그림판이 뜬다.
      끌어서 그려지는지는 확인하지 못했다).
    - Ethic Compass는 켜지지만 나침반 센서가 없다는 안내가 나오고 배치가 좁게 틀어진다.
  - 이때 메운 것: 표의 칸 맞추기(아래 "화면 XML과 배치"), 돌리거나 뒤집은 상태로 그림 그리기
    (`Canvas.drawBitmap`. 점마다 거꾸로 옮겨 그린다. 카드의 거꾸로 선 귀퉁이가 이것이다),
    `Parcelable`·`Parcel`과 Bundle·Intent에 객체 담기(아래), `Class.newInstance`,
    `Paint.getTextBounds`(어림값), `WindowManager.LayoutParams`의 `type` 등 필드와 상수,
    `View.isInEditMode`(아니다)·`getContentDescription`·`setOnSystemUiVisibilityChangeListener`
    (부르지 않는다), `Activity.onCreateContextMenu`(받기만 한다), `Thread.getStackTrace`(빈 배열),
    `CompoundButton.setButtonTintList`(받기만 한다).
  - `Parcelable`(자바로 썼다): 폰에서는 객체를 바이트로 적어 화면 사이로 보내지만, 메아리에서는
    앱이 한 프로그램 안에서만 돌아서 Bundle과 Intent가 객체를 그대로 쥔다 (`putParcelable`,
    `putSerializable`, `putBundle`, `putExtra(이름, Parcelable)` 등). 그래서 꺼내면 베낀 것이 아니라
    넣은 바로 그 객체가 나온다. `Parcel`은 값을 차례로 적고 같은 차례로 읽는 목록이다: 바이트로
    꺼내고 넣기(`marshall`·`unmarshall`)는 없고, `writeParcelable`은 그 객체의 `writeToParcel`을
    부르지 않는다. Intent·Bundle·Uri·ClipData·PendingIntent가 `Parcelable`이다.
  - 가까운데 아직 막힌 앱과 막는 것: Crossword·MK 61/54(`PopupMenu`, `Toolbar`, `MessageFormat`,
    `Executors`), Hash Droid(`TabActivity`·`TabHost`, `ProgressDialog`, `java.util.zip`의 CRC32),
    Editor(액션 바가 없어 `getActionBar()`가 null), isUserAMonkey(`LayoutTransition`), Signal
    Generator(`ValueAnimator`), Little File Explorer(`Executors`), Particle Physics·Twist Cubee
    (OpenGL: 하지 않는다).
  - 여럿이 함께 찾는 것 (53개 가운데 앱 수): `java.util.concurrent`(`TimeUnit`·`Executors` 25,
    `AtomicInteger`·`Executor` 20), `ContentProvider` 24, `ParcelFileDescriptor` 24,
    `reflect.Constructor` 23 (`Class.getConstructor` 19, `getDeclaredMethod` 23), `Uri.Builder` 23,
    색의 흐름 `Shader`(`Paint.setShader` 22), `android.os.Process` 21, 약한 참조 `WeakReference`·
    `WeakHashMap` 20, XML 읽기 `XmlPullParser` 17~20, 움직임 `ValueAnimator` 18·
    `ViewPropertyAnimator` 17, `ViewConfiguration` 18, `ClassLoader` 17, `VelocityTracker` 16,
    `View.measure`·`layout` 19, `Context.getApplicationInfo` 22.
  - 다음에 넓힌다면: `java.util.concurrent`와 약한 참조가 가장 많은 앱의 첫 걸림돌이다 (AndroidX를
    담아 온 앱은 거의 모두 여기서 멈춘다). 그다음이 리플렉션의 생성자, 색의 흐름, 움직임이다.

### 지도: F-Droid에서 고르지 않고 뽑은 200개 (조사함)
- 지금까지의 숫자(받아 둔 97개 가운데 85개가 켜진다)는 작고 기계어 부품이 없는 앱만 골라 받은
  표본의 것이다. 전체에서 어디쯤인지 보려고 2027-01-02에 F-Droid 색인의 앱 5302개 가운데 200개를
  무작위로 뽑아(앱마다 가장 새 판) 받아서, 안을 들여다보고(`.so` 파일, DEX 안의 이름), `meari check`를
  돌리고, 창 없이 켜 봤다. 저장소에 넣지 않았고 받은 파일은 조사 뒤에 지웠다.
- **200개 가운데 오류 없이 켜진 것은 9개(4.5%)다.** (표본이 200개라 참값은 대략 2~8% 사이다.
  "켜졌다"는 첫 화면까지 오류가 없었다는 뜻일 뿐이고, 화면이 맞는지는 보지 않았다.)
- 가장 큰 걸림돌 하나로 나눈 것 (앱 수, 켜진 수):

| 갈래 | 앱 | 몫 | 켜짐 | 무엇이 필요한가 |
|---|---|---|---|---|
| 벽 없음 (자바·코틀린 바이트코드와 뷰) | 62 | 31% | 9 | 없는 API 채우기 (지금 하는 일) |
| Compose (진짜 기계어 없이) | 50 | 25% | 0 | 바이트코드뿐이지만 그리기·글자·입력의 깊은 API |
| 그 밖의 기계어 부품 | 51 | 25.5% | 0 | `.so` 실행 (26개는 Compose도 쓴다) |
| Flutter | 20 | 10% | 0 | `.so` 실행 + 자체 그리기 엔진(OpenGL·Vulkan) |
| React Native | 6 | 3% | 0 | `.so` 실행 (자바스크립트 엔진이 기계어다) |
| 웹 앱 틀 (Cordova·Capacitor 등) | 6 | 3% | 0 | 스크립트를 돌리는 WebView |
| 게임 엔진 (SDL, libGDX, Godot) | 5 | 2.5% | 0 | `.so` 실행 + OpenGL |

  - 진짜 기계어 부품이 있는 앱은 81개(40.5%)이고, 그 가운데 56개는 x86_64용 `.so`도 함께 담고
    있다 (ARM 번역 없이도 될 수 있는 몫. 그래도 안드로이드의 C 라이브러리 자리를 만들어야 한다).
  - `.so`가 있어도 Compose·DataStore가 끼워 넣는 작은 것 둘(`libandroidx.graphics.path.so`,
    `libdatastore_shared_counter.so`)뿐인 앱 45개는 기계어 앱으로 세지 않았다: 그 부품의 네이티브
    메서드 몇 개를 Rust로 대신 구현하면 된다.
  - 겹쳐 세면: Compose를 쓰는 앱 77개(38.5%), 스크립트 켜는 WebView를 쓰는 앱 62개(이 가운데
    화면 전체가 웹인 앱이 몇인지는 가리지 못했다), AndroidX나 옛 지원 라이브러리 184개, 코틀린 152개.
  - 해가 갈수록 벽이 높아진다: 2023년까지 고쳐진 앱 36개 가운데 벽 없음이 23개, 2026년에 고쳐진
    125개 가운데는 26개다 (색인의 앱 5302개 가운데 3212개가 2026년에 고쳐졌다).
- "벽 없음" 62개의 속 (여기가 지금 하는 일의 끝이 어디인지 알려 준다):
  - 50개가 AndroidX나 옛 지원 라이브러리를, 30개가 코틀린을 쓴다. 둘 다 안 쓰는 옛 방식 앱은
    12개이고 그 가운데 6개가 켜진다.
  - 처음 멈추는 곳은 흩어져 있다: `ViewGroup.OnHierarchyChangeListener` 8, `Application.
    ActivityLifecycleCallbacks` 5(Compose 앱 8개도 여기서 멈춘다), `Region` 5, `StrictMode` 3,
    나머지는 한두 개씩 서른 가지쯤.
  - 앱이 가리키는 바깥 클래스 가운데 메아리에 없는 것(안드로이드 6.0까지 있던 것만): 앱당 중앙값
    137개. 모두 합치면 847가지다 (안드로이드 6.0의 클래스는 3493개). 있는 클래스의 없는
    메서드·필드는 앱당 중앙값 609개.
  - 많이 찾는 것부터 채운다고 할 때, 없는 클래스가 0이 되는 앱 수: 300가지 → 8개, 400가지 →
    21개, 600가지 → 47개, 800가지 → 57개. 처음 300가지까지 거의 늘지 않는 것은 앱마다 담아 온
    같은 라이브러리(AppCompat 등)가 같은 클래스들을 가리켜서다. 이 수는 넉넉하게 잡은 것이다:
    가리키기만 하고 실행되지 않는 것도 세므로 (없는 클래스가 174개인 앱도 켜졌다) 실제로는 더
    적게 채워도 켜진다.
  - 없는 것의 갈래: 미디어(`android.media` 61가지), 보안·암호(`java.security`·`javax.crypto`·
    `javax.net.ssl` 합쳐 170가지쯤), 인터넷(`java.net` 39), 뷰·위젯 60쯤, 인쇄, 전환 효과 등.
    자주 찾는 것은 `ParcelFileDescriptor`, `PopupWindow`, `VelocityTracker`,
    `View.OnLayoutChangeListener`, `AutoCompleteTextView`, `PathMeasure`, 위치(`LocationManager`),
    도움 기능의 곁 클래스들이다.
  - 셋은 메아리의 잘못으로 멈춘다: 앱이 안드로이드와 같은 이름의 클래스를 담아 왔을 때
    ("같은 이름의 클래스가 이미 있습니다"). 폰에서는 안드로이드 것이 이기고 앱 것은 무시된다.
- 안드로이드 버전이라는 천장: 메아리는 앱에 안드로이드 6.0(API 23)이라고 답한다. 색인의 앱 가운데
  그 버전에서 돌게 만든 것(minSdk 23 이하)은 40%뿐이고, 25%는 7.x 이상, 24%는 8~9 이상, 11%는
  10 이상을 요구한다. 그런 앱은 새 API를 확인 없이 부른다. "벽 없음" 62개 가운데 minSdk 23 이하
  37개에서 7개가, 24 이상 25개에서 2개가 켜졌다. Compose 앱은 48개 가운데 42개가 24 이상이다.
  (자바 기본 부품을 6.0에서 가져오는 결정은 라이선스 때문이고, 앱에 답하는 버전 번호와는 따로
  정할 수 있다.)
- 읽는 법: 지금 하는 일(없는 API 채우기)이 닿을 수 있는 곳은 표본의 31%이고, Compose까지 넘으면
  56%다. 나머지 44%는 기계어 부품이나 스크립트 엔진 없이는 열리지 않는다.
- 조사 방법의 한계: DEX 안에 이름이 있는지만 봐서 "쓴다"가 "실행한다"는 뜻은 아니다 (OpenGL을
  가리키는 앱이 58개지만 대부분 라이브러리가 가리키는 것이다). 갈래는 가장 큰 걸림돌 하나로만
  나눴다. F-Droid는 오픈소스 앱만 있어서 구글 플레이의 앱들(플레이 서비스, 보호 장치, 큰 게임)은
  여기 없다: 그쪽은 이보다 훨씬 낮을 것이다.

### 안드로이드 자체(`frameworks/base`)를 통째로 가져올 수 있는가 (조사함: 지금은 아니다)
- 물음: `android.*`를 직접 쓰는 대신, 자바 기본 부품처럼 AOSP 6.0.1의 `frameworks/base`(Apache-2.0)를
  그대로 쓰고 밑의 네이티브 메서드만 구현하면 끝이 보이지 않을까. 2027-01-02에 재 봤다
  (소스와 빌드된 묶음은 작업 폴더에만 받았다. 저장소에는 아무것도 넣지 않았다).
- 크기: `core/java`와 `graphics/java`만 자바 파일 1924개, 87만 줄, 네이티브 메서드 선언 1286개
  (그 밑의 C++ `core/jni`가 9만 줄). 꾸러미별 네이티브: `android.graphics` 431, `android.view` 278,
  `android.os` 157, `android.content` 78, `android.app` 38, `android.text` 18, `android.widget` 0.
- 첫 화면까지의 깊이: 진짜 프레임워크를 JVM 위에서 돌리는 시험 틀(Robolectric 4.11.1, 안드로이드
  6.0 묶음)로 뷰 42개짜리 화면(글자·단추·입력창 열 줄)을 하나 띄웠더니 안드로이드 클래스 1388개가
  읽혔고, 그 클래스들에 든 네이티브 메서드가 830개다 (많은 순: `Paint` 80, `RenderNode` 63,
  `Canvas` 52, `AssetManager` 51, `Parcel` 43, `MotionEvent` 42, `Matrix` 42, `Path` 39). 실제로 불린
  수는 이보다 적다 (세지 못했다).
- 빠르기 (이것이 막는다): 그 화면 하나를 재고·놓고·그리는 데 HotSpot의 해석기(`-Xint`)로 55밀리초쯤,
  JIT으로 10밀리초쯤 걸렸다 (시험 틀이 메서드 호출마다 끼어드는 값이 들어 있어 실제보다 크다).
  같은 자바 프로그램을 메아리의 해석기(릴리스 빌드)와 HotSpot에서 돌려 견주면 메아리가 HotSpot의
  해석기보다 8~14배 느리다 (뷰 트리 흉내 8배, `HashMap` 14배, 셈 11배. JIT과 견주면 60~600배).
  그래서 진짜 프레임워크의 화면 하나는 메아리에서 0.5초쯤 걸린다. 지금은 이 일을 Rust가 한다.
- 맺음: 통째로 갈아타는 것은 JIT(또는 훨씬 빠른 해석기) 없이는 안 된다. 뜨거운 길(뷰의 측정·배치·
  그리기, 캔버스, 글자)은 Rust에 둔다.
- 대신 알게 된 것: "벽 없음" 62개가 찾는 없는 클래스 1106가지(안드로이드 6.0 뒤의 것 포함) 가운데
  `frameworks/base`의 이 두 폴더에 있는 것은 217가지뿐이고, 그 가운데 200가지는 네이티브가 하나도
  없는 자바 파일이다 (`android.view` 31, `android.os` 17, `android.text` 16, `android.widget` 14 등).
  나머지의 큰 덩어리는 자바 기본 부품 쪽이다: `java.security` 96, `java.nio` 60, `java.util` 48,
  `javax.crypto` 38, `javax.xml` 24, `java.lang` 23, 그리고 `android.media` 63. 앞의 것들은 지금
  방식(AOSP 6.0 libcore에서 가져오기)으로 메울 수 있다.
- 메아리의 해석기가 HotSpot의 해석기보다 열 배 느리다는 것은 따로 남는 숙제다: 앱이 담아 온
  라이브러리(AppCompat, RecyclerView 등)는 지금도 전부 해석기로 돈다.

### 해석기 빠르게 (1): 찾은 것 기억하기와 지름길 (완료)
- 위의 조사에서 메아리의 해석기가 HotSpot의 해석기(`-Xint`)보다 8~14배 느리다는 것이 나와서, 어디서
  시간을 쓰는지 재고(callgrind) 값싼 것부터 고쳤다. 해석기의 뜻은 바뀌지 않았다.
- 걸리던 곳: 시간의 절반쯤이 명령어를 돌 때마다 클래스·필드·메서드를 이름(문자열 해시)으로 다시
  찾는 데, 10%쯤이 같은 명령어를 매번 다시 푸는 데 쓰였다. 나머지는 호출마다 메모리를 얻는 것과,
  명령어 하나마다 거치는 검사·함수 호출이었다.
- 고친 것 (`exec/cache.rs`, `exec/interp.rs`):
  - 찾은 것 기억하기: 타입·필드·메서드·문자열 상수를 (DEX, 표 번호)마다 한 번만 찾는다. 런타임마다
    따로다 (같은 DEX라도 런타임이 다르면 클래스 번호가 다르다). invoke-virtual·interface는 (받는
    객체의 클래스, 메서드 번호)로 기억한다. static 필드는 그 클래스의 초기화가 다 끝난 뒤에만
    기억한다. 이미 준비된 클래스에 메서드를 덧붙이면(`Runtime::graft`) 메서드 쪽을 모두 잊는다.
  - 하위 타입 검사(`is_subclass`)의 답을 기억한다.
  - 명령어는 메서드마다, 실행이 닿은 위치만 한 번 푼다.
  - 지름길: 흔하고 단순한 명령어는 작게 풀어 둔 모양(`Quick`, 16바이트)으로 실행한다. 옮기기·상수·
    분기·정수 셈은 런타임을 건드리지 않아 안쪽 반복(`quick_run`)에서 잇달아 돌고, 필드·배열·static
    필드·반환값 받기·반환·호출은 하나씩 지름길을 탄다. **지름길은 평범한 경우만 한다**: 없는
    레지스터, 종류가 다른 값, null, 범위 밖, 처음 보는 메서드처럼 조금이라도 다르면 아무것도 바꾸지
    않고 물러나고, 보통 길(`step`·`resolve_call`)이 같은 명령어를 처음부터 다시 실행하며 오류를
    낸다. 그래서 지름길의 결과는 보통 길과 언제나 같아야 한다 (지름길에 명령어를 더할 때 지킬 것).
  - 호출: 인자를 값 목록으로 만들지 않고 부르는 쪽 레지스터에서 불리는 쪽 레지스터로 바로 옮긴다.
    끝난 호출의 레지스터 칸들을 다음 호출이 다시 쓴다.
- 잰 것 (같은 자바 프로그램. 메아리는 릴리스 빌드, 다섯 번 가운데 가장 빠른 것. 이 작업 환경은
  시간이 크게 흔들려서 기계 명령 수(callgrind)도 함께 봤다):

| 하는 일 | 고치기 전 | 고친 뒤 | HotSpot 해석기 | 남은 차이 |
|---|---|---|---|---|
| 뷰 트리 흉내 (재고·놓고·그리기 2만 번) | 10.6초 | 3.6초 | 1.3초 | 2.8배 |
| `HashMap` 30만 번 | 2.6초 | 0.85초 | 0.17초 | 5배 |
| 정수·실수·배열 셈 300만 번 | 1.1초 | 0.48초 | 0.1초 | 4.8배 |
| 정수 셈만 3천만 번 | (재지 않음) | 1.5초 | 0.59초 | 2.5배 |
| 메서드 호출 천만 번 | (재지 않음) | 1.1초 | 0.21초 | 5배 |
| `ArrayList` 읽기 320만 번 | (재지 않음) | 1.6초 | 0.4초 | 4배 |

- 실제 앱 (창 없이, 손으로 돌리는 시계. 세 번 가운데 가장 빠른 것): Cat Hunt 20초어치 2.5초 →
  0.7초, Diary 첫 화면 0.40초 → 0.20초, Dodge 30초어치 0.89초 → 0.51초, Box Breathing 20초어치
  9.2초 → 6.6초, Equate 0.20초 → 0.14초. 켜지는 데 드는 시간이 거의 전부인 앱(Enchanted Fortress,
  Scribe4)은 그대로다.
- 확인: 있던 테스트 전부(수집 방식 셋, Wine), 받아 둔 97개와 지도의 62개를 다시 켜 봐서 켜지는 수
  (86, 50)와 화면 내용이 그대로인 것 (97개 가운데 달라진 둘은 시계 글자와, 지난 실행에 따라 뜨는
  안내였다).
- 확인하지 못한 것: 지름길만을 겨냥한 검사는 따로 쓰지 않았다 (있던 해석기 검사 44개와 손으로 짠
  바이트코드 테스트가 이제 지름길을 지나간다). 이 작업 환경의 시간은 흔들림이 커서 표의 값은 ±20%쯤
  틀릴 수 있다.
- 아직 남은 것 (다음에 한다면 큰 것부터): 호출 한 번에 기계 명령 천 개쯤이 든다 (호출 기록을 통째로
  만들고 베낀다: 레지스터를 한 줄로 이어 쓰면 줄어든다). 네이티브 메서드 부르기와 long·double·실수
  셈, 객체 만들기, 형 검사는 아직 보통 길이다. 레지스터 칸마다 "숫자인가 객체인가" 표시를 확인한다
  (코드를 미리 검사해 두면 없앨 수 있다). 그다음이 JIT이다.

### "벽 없음" 62개 밀기: 리플렉션의 나머지, 자료 창구 먼저 열기, 인터넷·보안 껍데기 (완료)
- 지도에서 "벽 없음"으로 가른 62개(무작위 표본. 저장소에 넣지 않는다)를 창 없이 켜서, 처음 멈추는
  곳을 하나씩 메웠다. **오류 없이 켜지는 수: 9 → 50 / 62.** 표본 200개로 치면 4.5% → 25%다.
  - "켜졌다"는 첫 화면까지(그리고 1초 동안) 자바 오류가 없었다는 뜻일 뿐이다. **새로 켜진 41개
    가운데 눈으로 본 것은 6개의 첫 화면뿐이다** (폰 모양 창의 Wine. 눌러 보지는 않았다): Mancala
    (안내 글과 입력창), ExprEval(입력창과 단추), gobandroid(바둑판과 크기 고르는 막대·단추),
    PIN Mnemonic(환영 대화 상자. 뒤의 위쪽 띠 제목이 어두워 안 보인다), Kore(안내 화면. 아래
    단추 둘이 검게 나온다), IP Calc(막대 하나와 작은 글자뿐이고 비어 보인다: 틀린 화면일 수 있다).
    나머지 35개에는 빈 화면이거나 틀린 화면인 앱이 섞여 있을 것이다 (받아 둔 97개에서도 "켜짐"과
    "된다" 사이에 그런 차이가 있었다).
  - 전에 받아 둔 97개: 85 → 86개가 켜지고, 전에 켜지던 것 가운데 안 켜지게 된 것은 없다. 69개는
    화면 내용이 글자까지 같고, 16개는 달라졌다: AppCompat 띠의 제목이 세로 가운데로 내려왔고
    (8 → 18픽셀), ChromaDoze가 "준비 중" 글자에 머물지 않고 본 화면(색 띠와 막대들)까지 간다
    (스레드의 할 일 줄이 돌아서다). Open Chaos Chess는 가운데 그림 자리가 흰 네모로 나온다
    (전에도 그랬는지는 모른다).
- 남은 12개와 막는 것: 스택 기록(`Throwable.getStackTrace`가 비어 있어 Timber라는 기록 라이브러리가
  멈춘다: archwiki), 압축 풀기(`GZIPInputStream`), `java.nio.file`(`File.toPath`), 스트림
  (`Arrays.stream`), UDP 소켓(`DatagramSocket`), 블루투스 기기와 주고받기(`BluetoothGattCallback`),
  글자 인코딩 예외(`CharConversionException`), `WindowManager.LayoutParams.copyFrom`, 키보드 앱 둘
  (`InputMethodService`: 메아리에는 다른 앱에 글자를 넣어 주는 자리가 없다), 열 화면이 없는 앱 하나,
  까닭을 찾지 못한 것 하나(pto).
- 리플렉션의 나머지 (`annot.rs`, `meari-dex`의 `annotations.rs`, 자바의 `dev.meari.runtime`):
  - 주석 읽기: DEX에 적힌 주석을 읽어 `Class`·`Method`·`Constructor`·`Field`의 `getAnnotation`·
    `getAnnotations`·`isAnnotationPresent`·`getParameterAnnotations`가 답한다. 주석 객체는 동적
    대리 객체다.
  - 동적 대리 객체 (`java.lang.reflect.Proxy`·`InvocationHandler`): 인터페이스들을 구현한 객체를
    만들고, 메서드가 불리면 앱의 처리기에 넘긴다.
  - 제네릭 서명 (`getGenericSuperclass`·`getGenericInterfaces`·`getGenericReturnType` 등과
    `ParameterizedType`·`TypeVariable`·`WildcardType`·`GenericArrayType`).
  - `Void.TYPE`(지금까지 null이었다), `Class.getEnumConstants`.
- 덧붙이기 (`Runtime::graft`): Rust로 구현한 클래스에, 자바로 쓴 도우미 클래스의 static 메서드
  (첫 인자가 그 객체)를 메서드로 덧붙인다. 받기만 하는 메서드 수백 개를 Rust 대신 자바로 쓴다:
  `android.view.ViewMore`·`ViewGroupMore`, `android.widget.TextViewMore`, `android.app.ActivityMore`,
  `android.content.ContextMore`, `android.content.res.ResourcesMore`,
  `dev.meari.runtime.ClassMore`·`MethodMore`·`ConstructorMore`.
- 앱이 담아 온 클래스가 안드로이드 것과 이름이 같으면 폰에서처럼 먼저 있던 것(메아리의 것)이
  이기고 앱의 것은 무시한다 (지금까지는 오류였다).
- 앱이 켜지는 차례를 폰과 맞췄다:
  - 자료 창구(`ContentProvider`)를 처음 쓸 때가 아니라 **앱이 켜질 때** 만든다: 앱 객체를 만든 뒤,
    앱의 `onCreate`보다 먼저, 매니페스트의 창구를 모두 만들어 `attachInfo`(→ `onCreate`)를 부른다.
    요즘 앱은 라이브러리의 준비를 창구에 맡긴다 (AndroidX Startup, 생명주기, WorkManager 등).
    창구의 정보(`ProviderInfo`: 이름, 맡은 주소, `<meta-data>`)도 진짜로 준다.
  - 매니페스트에서 창구·서비스·받는 이·앱에 적은 값(`<meta-data>`)을 읽는다
    (`Manifest::component_meta`. `PackageManager`의 `getServiceInfo`·`getApplicationInfo` 등이 준다).
  - 화면의 `onPostCreate`·`onPostResume`을 부른다. 화면의 생명주기를 지켜보는 것
    (`Application.ActivityLifecycleCallbacks`)에 알린다. 뷰가 화면에 붙고 떨어질 때
    `onAttachedToWindow`·`onDetachedFromWindow`와 `OnAttachStateChangeListener`를 부른다 (화면이
    닫힐 때의 "떨어짐"은 아직 알리지 않는다). `onCreate`에서 스스로 닫은 화면은 시작하지 않는다.
  - 화면(Activity)은 이제 폰에서처럼 `ContextThemeWrapper`를 물려받는다.
- Context와 테마:
  - 다른 Context를 감싼 껍데기(`ContextWrapper`)가 무엇을 감쌌는지 기억한다 (`getBaseContext`가
    앱 전체가 아니라 감싼 그것을 준다). 테마를 따로 갖지 않는 껍데기는 감싼 것의 테마를 쓴다.
  - `setTheme`이 테마 객체를 바꿔치지 않고 같은 객체에 스타일을 덧입힌다 (앱이 쥐고 있던 테마
    객체가 낡은 것이 되어 "Theme.AppCompat 테마를 쓰라"는 오류가 났다).
  - 대화 상자의 창(`Dialog.getWindow()`)은 그 대화 상자만의 틀을 갖는다 (맨 위 화면의 것을 주던
    것을 고쳤다: AppCompat의 대화 상자가 제 틀을 찾지 못했다).
  - 안드로이드 자체의 테마가 정해 주는 값 가운데 하나를 표로 넣었다: `android:textAppearance`.
  - 리소스의 글 값(`TypedValue`)마다 다른 번호를 준다 (지금까지는 모두 0이라, 그 번호로 그림을
    기억해 두는 AppCompat이 엉뚱한 그림을 꺼냈다).
- 스레드마다의 할 일 줄 (`Looper.prepare`·`loop`·`quit`, `HandlerThread`, `MessageQueue`): 메인
  스레드가 아닌 스레드도 자기 줄을 갖고 `Handler`가 거기에 맡긴다. 줄은 자바로 쓴 것이고
  `wait`·`notify`로 기다린다 (메인 스레드의 줄은 지금까지처럼 런타임의 것이다).
- 다른 스레드가 죽었을 때: 메인 스레드가 기다리는 동안(`join`·`Future.get` 등) 다른 스레드에서
  아무도 받지 않은 예외가 나면, 그 예외를 메인 스레드에 던지지 않고 "다른 스레드의 자바 예외 …"
  오류로 앱을 멈춘다 (`ErrorKind::ThreadDied`. 지금까지는 메인 스레드의 코드가 그 예외를 받아
  끝없이 되풀이하다 메모리를 다 쓰는 앱이 있었다).
- 인터넷 부품의 껍데기: 메아리는 여전히 인터넷에 나가지 않는다. 클래스가 없어 멈추는 대신,
  이으려고 할 때 앱이 받을 수 있는 자바 예외가 나게 했다.
  - AOSP에서 가져온 것 (Apache-2.0. 가져온 파일은 301개가 됐다): `java.net`의 `URI`·`URLEncoder`·
    `URLDecoder`·`InetSocketAddress`·`Proxy`·`ProxySelector`·쿠키(`CookieManager`·`HttpCookie` 등)·
    `Authenticator`·`ResponseCache`와 소켓 예외들, `java.sql`의 `Date`·`Time`·`Timestamp`,
    `java.util`의 `Observable`·`Observer`, 글자 인코딩 예외 셋.
  - 직접 쓴 것: `InetAddress`(숫자로 적은 주소와 "localhost"만 안다. 다른 이름은
    `UnknownHostException`), `Socket`(이으려 하면 `ConnectException`)·`ServerSocket`(`BindException`),
    `javax.net.ssl`(`SSLContext`·`SSLSocketFactory`·`TrustManagerFactory`·`HttpsURLConnection` 등:
    객체는 만들어지고 설정은 받지만 소켓을 만들지 못한다), `java.security`의 `Security`(알고리즘이
    하나도 없는 "Meari" 하나가 들어 있다)·`Provider`·`KeyStore`(언제나 비어 있다)·
    `CertificateFactory`(인증서를 읽지 못한다: `CertificateException`), `java.util.Properties`
    ("이름=값" 글로 읽고 쓰기. XML로는 못 한다).
  - `https:` 주소의 `openConnection()`은 `HttpsURLConnection`을 준다 (이으면 `UnknownHostException`).
  - 암호(`javax.crypto`, `MessageDigest` 등)는 여전히 없다.
- 그 밖에 메운 것 (거의 받기만 한다):
  - 뷰·위젯: `PopupWindow`(대화 상자로 뜬다), `AutoCompleteTextView`·`MultiAutoCompleteTextView`
    (입력창이다: 제안 목록은 뜨지 않는다), `Filter`·`Filterable`(`ArrayAdapter.getFilter`),
    `VelocityTracker`(마지막 두 터치로 어림한다), `LruCache`, 뷰의 생성자 넷째 꼴
    (`(Context, AttributeSet, int, int)`), 뷰가 `Drawable.Callback`이다.
  - 그리기: `Canvas.drawPoint`·`drawPoints`, `Path.rQuadTo`·`rCubicTo`, `PathEffect`들·
    `Paint.setShadowLayer`(기억만 한다), `Keyframe`·`PropertyValuesHolder.ofKeyframe`(값마다 자리를
    정한 움직임. 셈은 진짜다), `<animated-vector>`(움직이지 않는 바탕 그림만)·`<scale>`·`<clip>`
    (안의 것을 온전히 그린다), 겹친 그림의 장 번호(`findDrawableByLayerId`), `Drawable`의 기본
    `ConstantState`(얕게 베낀다).
  - 데이터베이스: `rawQueryWithFactory`가 앱의 공장을 부른다 (`SQLiteCursor`·`SQLiteQuery`.
    Room이 이 길로 값을 묶는다), "/"로 시작하는 이름은 온전한 경로로 연다.
  - 파일 채널의 `map`(읽기만: 그 부분을 읽어 들인 바이트들을 준다. 쓴 것은 파일에 가지 않는다),
    `android.system.Os`(`stat`만 답한다), `Unsafe.getAndSet…`·`getAndAdd…`,
    `Character.getDirectionality`(`unicode-bidi` 크레이트), `StringBuilder.append(CharSequence, int,
    int)`의 `Appendable` 꼴, `IntentFilter.match`(이름·분류·주소 종류만 따진다).
  - 없다고 답하는 서비스들: `JobScheduler`(일을 받지 않는다), `WifiManager`(꺼져 있다),
    `BluetoothManager`(어댑터 없음), `UsbManager`(기기 없음), `FingerprintManager`(없음),
    `UiModeManager`, `AppOpsManager`, `UserManager`, `TextClassificationManager`,
    `SpeechRecognizer`(쓸 수 없다고 답한다), `CompanionDeviceManager`.
  - 창 가장자리 알림을 받는 도중에 같은 뷰가 다시 달라고 하면 보내지 않는다 (끝없이 되풀이됐다).
- 고칠 때 쓰는 것:
  - `meari resources 앱.apk 0x7f0a0012`: 리소스 하나의 조건별 값과, 스타일이면 부모와 항목들.
  - `MEARI_TREE`가 이제 읽은 XML 파일의 이름도 적는다 (`[XML] …`).
  - `MEARI_SPIN`: 메서드 호출 2천만 번마다 지금 돌고 있는 자리를 표준 오류에 적는다 (끝나지 않는
    앱이 어디서 도는지 찾는다).
- 확인: 진짜 자바와 비교하는 검사 1개(`annotationsAndProxies`. 검사는 73개가 됐다), 표본 62개와
  받아 둔 97개를 창 없이 켜 본 것, 있던 테스트 전부. 이번에 넣은 것 대부분은 따로 쓴 검사가 없다.
- 확인하지 못한 것: 새로 켜진 41개의 화면이 맞는지(하나도 보지 않았다), 스레드마다의 할 일 줄이
  실제 앱에서 제대로 도는지, `Properties`의 읽고 쓰기, `InetAddress`의 주소 읽기, `IntentFilter.match`,
  `PropertyValuesHolder.ofKeyframe`의 셈, 파일 채널의 `map`, 글자 방향, `PopupWindow`의 모양,
  Room으로 데이터베이스를 쓰는 앱이 값을 제대로 읽고 쓰는지.

### 안 켜지는 앱의 걸림돌 치우기: 요즘 자바 메서드, java.time, 파일 채널, DOM (완료)
- 받아 둔 97개를 창 없이 켜 봤을 때 오류 없이 켜지는 앱: 81 → 85. 전에 켜지던 81개의 화면은
  그대로다. 남은 12개: OpenGL 3(하지 않는다), 열 화면이 없는 앱 3, 그리고 아래 "아직 막는 것" 6.
- 새로 켜지는 앱 (F-Droid의 오픈소스 앱. 저장소에 넣지 않는다. 폰 모양 창의 Wine에서 봤다):
  - Equate(`com.llamacorp.equate`. 계산기 겸 단위 바꾸기. 옛 지원 라이브러리의 RecyclerView를
    쓴다): 안내 대화 상자 → 단추판이 나오고, 4 + 5 = 을 누르면 9가 나온다. 단위 바꾸기와 지난
    셈의 목록은 보지 않았다.
  - Diary(`org.billthefarmer.diary`): 꾸밈 글(markdown)로 된 첫 화면이 제목·목록으로 나온다.
    글쓰기(연필 단추)와 달력은 눌러 보지 않았다.
  - Geological Time Scale(`org.tengel.timescale`): 색칠된 지질 시대 표가 나온다. 칸이 좁아
    이름이 잘리고 머리 줄이 접힌다. 줄을 눌러 보지 않았다.
  - Micro Timer(`dubrowgn.microtimer`): 오류 없이 켜지지만 **숫자판이 보이지 않는다** (줄 둘만
    보이는 흰 화면. 창 없이 돌리면 단추들이 있기는 하다: 글자와 바탕의 색이 틀린 것으로 보인다).
- 요즘 자바가 옛 클래스에 덧붙인 메서드: 가져온 AOSP 클래스(안드로이드 6.0)에는 없는 것들이다.
  소스를 고치지 않고 런타임이 그 클래스·인터페이스에 덧붙인다 (`Runtime::forward_method`. 자바로
  쓴 `dev.meari.runtime.Newer`의 static 메서드로 넘긴다. 인터페이스에 덧붙인 것은 본문 있는
  메서드가 되어, 그것을 구현한 모든 클래스에서 불린다).
  - `Map`: `getOrDefault`·`putIfAbsent`·`computeIfAbsent`·`computeIfPresent`·`compute`·`merge`·
    `forEach`·`replaceAll`·`remove(키, 값)`·`replace` 둘. `Iterable.forEach`,
    `Collection.removeIf`, `List.replaceAll`·`sort`, `Iterator.forEachRemaining`.
  - `Comparator`: `reversed`·`thenComparing` 둘, static `naturalOrder`·`reverseOrder`·`comparing` 둘·
    `comparingInt`. `Objects.isNull`·`nonNull`·`requireNonNullElse`. `Integer`·`Long`의 부호 없는
    셈(`compareUnsigned`, `divideUnsigned`, `toUnsignedString` 등).
  - `java.util.function`의 여섯(`Function`, `Predicate`, `Consumer`, `BiFunction`, `BiConsumer`,
    `UnaryOperator`)에 덧붙은 메서드(`andThen`, `negate`, `identity` 등), `java.util.Optional`.
  - 폰과 다른 점: `ConcurrentHashMap` 등도 이 보통 구현을 쓴다 (메아리의 스레드는 한 번에 하나만
    돌아서 결과는 같다). 스트림(`java.util.stream`)은 여전히 없다.
- 새 방식의 날짜·시각 (`java.time`; 직접 썼다. 원본은 GPL 계열이다): `Instant`, `Duration`,
  `LocalDate`, `LocalTime`, `LocalDateTime`, `ZonedDateTime`, `ZoneId`·`ZoneOffset`, `Clock`,
  `DayOfWeek`, `Month`, `ChronoUnit`, `DateTimeFormatter`(`ofPattern`, ISO 모양 몇 가지, 언어에 맞춘
  모양)와 그 곁의 인터페이스·예외.
  - 시간대는 옛 방식(`TimeZone`)이 아는 것만 안다: 이 컴퓨터의 시간대, UTC, "+09:00" 꼴, 여름
    시간이 없는 26곳. 모르는 이름은 폰과 달리 오류가 아니라 GMT가 된다.
  - `DateTimeFormatter`의 밑은 옛 방식의 `SimpleDateFormat`이다: 둘이 함께 아는 모양 글자(y M d H
    h m s S a E)만 제대로 되고, 시간대 글자는 "GMT+09:00" 꼴이며, 나노초는 밀리초까지만 쓴다.
    `[ ]`(있어도 되고 없어도 되는 부분)은 없는 셈 친다. `DateTimeFormatterBuilder`는 없다.
  - 없는 것: `Period`, `OffsetDateTime`, `Year`·`YearMonth`, `TemporalAdjusters`, `WeekFields`,
    시간대의 규칙(`ZoneRules`), 옛 방식과 오가기(`Date.from`, `Date.toInstant`),
    `Duration.parse`. `ChronoUnit`의 달·해 사이 세기는 날짜에만 된다.
- 파일 채널 (`java.nio.channels`의 `FileChannel`·`FileLock`과 인터페이스들; 직접 썼다):
  `FileInputStream`·`FileOutputStream`의 `getChannel()`이 그 스트림을 차례로 읽고 쓰는 채널을
  준다. 잠금(`lock`·`tryLock`)은 언제나 얻는다 (메아리에서는 앱 폴더를 그 앱 혼자 쓴다). 자리
  옮기기(`position(자리)`), 메모리에 잇기(`map`), 자르기(`truncate`), 채널끼리 옮기기는 없다.
  데이터베이스 부품(Room)이 잠금 파일에 이것을 쓴다.
- XML을 나무로 읽기 (`org.w3c.dom`, `javax.xml.parsers`의 `DocumentBuilder`; 직접 썼다): 밑에서
  읽는 것은 가져온 kXML 파서다. 요소·속성·글·주석을 읽고 걷고(`getElementsByTagName`,
  `getAttribute`, `getTextContent` 등) 고친다. 이름 공간을 따지는 메서드, 문서 종류 선언(DTD),
  XML로 다시 쓰기(`Transformer`), XPath, SAX 읽기는 없다.
- 그 밖에 메운 것:
  - `ViewStub`(나중에 부풀리는 자리. `inflate()`·`setVisibility`가 그 자리에 화면 XML을 넣는다),
    `AnimationDrawable`(장마다 정한 시간만큼 보이며 넘어간다),
    `ViewGroup`의 자식을 잠깐 떼었다 붙이기(`detachViewFromParent`, `attachViewToParent`,
    `removeViewInLayout`, `addViewInLayout` 등: 빼고 넣는 것과 같다)·`bringChildToFront`.
  - `TextView.getLayout()`이 null 대신 어림한 줄 모양(`android.text.Layout`·`StaticLayout`)을
    준다: 줄 바꿈 글자로만 줄을 나누고(너비를 넘어 접힌 줄은 모른다) 줄 높이와 글자의 가로
    자리는 어림값이다. `getCurrentTextColor`·`getTextColors`, `setTextColor(ColorStateList)`.
  - `Character.getType`(유니코드 갈래. `unicode-general-category` 크레이트),
    `Class.getResourceAsStream`·`ClassLoader.getResourceAsStream`(APK 안의 파일을 연다),
    `MimeTypeMap`(흔한 확장자 몇 가지), `Intent`에 정수·실수 등의 배열 담기.
  - 테마가 어두운지: 앱의 테마가 창 바탕색(`windowBackground`·`colorBackground`)을 색으로 정해
    두었으면 물려받은 안드로이드 테마 대신 그 색이 어두운지로 정한다 (어두운 테마를 물려받고
    바탕만 밝게 한 앱의 글자가 희게 나오지 않게). 받아 둔 앱 가운데 답이 달라지는 것은 둘이다.
- 확인: 진짜 자바와 비교하는 검사 2개(`newerCollectionMethods`, `javaTime`. 검사는 72개가 됐다),
  실제 앱(위), 받아 둔 97개를 다시 켜 본 것, 있던 테스트 전부.
- 확인하지 못한 것: 파일 채널(Micro Timer가 이 길을 지나 켜진 것만 봤다), DOM을 고치는 쪽,
  `ViewStub`·`AnimationDrawable`이 화면에 제대로 보이는지, 어림한 줄 모양의 값, `java.time`의
  이 컴퓨터 시간대·여름 시간(검사는 서울과 UTC로만 했다), 테마 밝기 규칙이 바꾼 두 앱의 화면.
- 아직 막는 것 (받아 둔 앱이 멈추는 곳): 주석을 읽는 리플렉션(EventBus: minos), 동적 대리 객체
  (`java.lang.reflect.Proxy`: liftmath), `java.nio.file`·스트림(thenfold), `VarHandle`(nemi),
  보안 연결(`javax.net.ssl`: 인터넷을 쓰는 앱이다), `Paint.getTextLocales`(Blitz: Compose로 만든
  앱이다).

### 켜진 앱들 눌러 보며 고치기 (완료)
- 켜지는 앱 81개의 첫 화면을 폰 모양 창의 Wine에서 모두 찍어 훑어보고, 틀린 것을 고쳤다. 받아 둔
  97개 가운데 오류 없이 켜지는 수는 81 그대로지만, "켜지기만 하고 빈 화면"이던 앱들이 내용을 보인다.
  모두 F-Droid의 오픈소스 앱이고 저장소에 넣지 않는다.
- 새로 되는 앱:
  - Acrylic Paint(`anupam.acrylic`. 그림판): 시작 화면 → 안내 대화 상자 → 끌면 선이 그려지고, 메뉴 키의
    "Save"가 그림을 공유 저장소(`sdcard/Acrylic Paint/`)에 PNG 파일로 적는다 (적힌 파일을 열어 선이
    있는 것을 봤다). 지금까지는 시작 화면만 뜨고 그 뒤에서 멈췄다. 붓 효과(흐리게, 돋을새김)는
    그려지지 않고, 색 고르기·지우개·배경 그림 열기는 눌러 보지 않았다.
  - Mindful Attention Awareness Scale, Perceived Stress Scale(`biz.binarysolutions.…`. AppCompat으로 만든
    설문 앱): 설명 화면과 아래 단추가 나온다 (지금까지는 빈 화면이었다). 설문을 끝까지 해 보지 않았다.
  - CryptoPass(`krasilnikov.alexey.cryptopass`): 입력 칸 셋과 막대가 나온다 (지금까지는 빈 화면).
    비밀번호 만들기는 해 보지 않았다.
  - Alarm Klock: "+"를 누르면 시각 고르는 대화 상자가 뜬다.
  - Signal Generator: 가로로 긴 창으로 뜨고 단추의 그림이 나온다 (손잡이는 여전히 창 아래로 넘친다).
- 고친 것:
  - 시작 화면이 다음 화면을 열고 자기는 닫는 방식 (`startActivity` 뒤에 `finish`): 닫는 것부터 해서 열
    화면이 버려지고 빈 창이 남았다. 이제 새 화면을 먼저 열고, 밑에 깔린 닫히려던 화면을 그 뒤에
    치운다 (`screens.rs`의 `close_buried`).
  - 창(`Window`)의 맨 바깥 뷰(`getDecorView`)가 "맨 위 화면"의 것이 아니라 그 창을 가진 화면의 것이다.
    밑에 깔린 화면의 AppCompat이 맨 위 화면의 내용을 제 것인 줄 알고 가져가 빈 화면이 되던 것.
  - 화면이 뜬 뒤에 처음 찾은 조각 관리자(`getFragmentManager`)가 화면의 지금 상태를 따라간다
    (처음 상태에 머물러 대화 상자 조각이 뜨지 않았다).
  - 글자 모양 묶음 (`TextView.setTextAppearance`, 화면 XML의 `textAppearance`, `TextAppearanceSpan`):
    스타일에 적힌 글자색과 크기를 따른다 (굵기·글꼴은 여전히 아니다). 요즘 앱의 묶음은 안드로이드
    자체의 묶음(`TextAppearance.Material.Title` 등)을 물려받기만 하므로, 그 53가지의 크기와 색 종류
    (보통 글자·덜 중요한 글자·반대 바탕의 글자)를 표로 넣었다 (`parts.rs`의 `PLATFORM_TEXT`. 번호는
    android.jar의 것, 크기는 머티리얼 디자인이 공개한 글자 크기 표). AppCompat 앱의 제목·본문
    크기가 폰과 비슷해지고, 어두운 띠 위의 제목이 흰색으로 나온다.
  - 화면 XML에 테마의 값으로 적힌 속성(`?attr/…`)을 그 뷰의 Context의 테마에서 찾아 쓴다 (지금까지는
    모르는 값으로 넘어갔다). 상태별 색으로 적힌 글자색은 평소의 색을 쓴다. `ImageView`의 `src`도 같다.
  - 앱이 가져온 Context 껍데기(AppCompat의 `ContextThemeWrapper`)가 `getTheme()`으로 내주는 테마를 그
    Context의 테마로 쓴다 (위쪽 띠가 자기만의 어두운 테마를 본다).
  - 세로·가로별로 따로 둔 리소스(`layout-land`, `values-port` 등): 창이 세로로 긴지에 맞는 것을 고른다.
  - 앱은 `onCreate`에서부터 진짜 창 크기를 본다 (지금까지는 첫 그리기 전까지 480×360이라고 답했다:
    창 크기로 배치를 정하는 앱이 틀어졌다).
  - 매니페스트에서 가로(또는 세로)로만 쓰겠다고 한 앱(`screenOrientation`)은 창의 가로·세로를 바꿔
    띄운다 (`Manifest::window_size`. 360×640으로 열라고 해도 가로 앱은 640×360으로 뜬다).
- 메운 것: `Bitmap.compress`(PNG로 적는다. JPEG·WEBP를 달라고 해도 PNG로 적고 알림을 남긴다),
  `View.getDrawingCache`(스스로 그리는 뷰만: 바탕과 `onDraw`가 마지막으로 그린 것을 겹쳐 준다. 글자·
  단추 같은 기본 뷰와 자식 뷰는 담기지 않고, 그런 뷰에는 null이다), `Picture`(일을 적어 두지 않고
  그 크기의 그림에 바로 그려 둔다)·`Canvas.drawPicture`, `ColorMatrix`(셈은 진짜다)·
  `ColorMatrixColorFilter`(기억만 한다), `MaskFilter`·`BlurMaskFilter`·`EmbossMaskFilter`·
  `Paint.setMaskFilter`(기억만 한다), `MediaStore.Images.Media.getBitmap`(앱 자신의 자료 창구나 파일만
  열린다), `ViewGroup.dispatchDraw`·`Activity.setFinishOnTouchOutside`(받기만 한다).
- 고칠 때 쓰는 것: 환경 변수 `MEARI_TREE`를 주면 그릴 때마다 쌓인 화면과 뷰 트리(클래스, 자리, 크기,
  숨김)를 표준 오류에 적는다.
- 확인: 위의 앱들(창 없이 눌러 보고, Wine의 창에서 첫 화면을 봤다), 켜지는 81개의 첫 화면을 고치기
  전과 견줘 본 것(달라진 화면은 위에 적은 것과 글자 크기뿐이다), 있던 테스트 전부. 새로 쓴 검사는 없다.
- 확인하지 못한 것: `ColorMatrix`의 셈, `Picture`, 세로·가로별 리소스(Signal Generator 하나로만 봤다),
  `TextAppearanceSpan`이 그려지는 모습, 글자 크기 표의 값이 폰과 얼마나 같은지 (눈으로 비슷한지만 봤다).
- 훑어보며 알게 된, 아직 틀린 것: Tuning fork의 목록 첫 줄이 띠에 조금 가린다. Voucher Calc의 위쪽 글자
  둘이 겹친다. Solitaire는 세로 창에서 카드가 작다. Tuty Fruty Slot의 게임판이 창 왼쪽 위에 작게 나온다.
  스크립트로 된 웹 앱들(King Pong, Noir Gym, 1toX 등)은 그대로 내용이 나오지 않는다.

### 남은 걸림돌 치우기: 위쪽 띠, 탭, 자료 창구, 쪽 넘기기의 밑 (완료)
- 받아 둔 97개를 창 없이 켜 봤을 때 오류 없이 켜지는 앱: 62 → 81. 전에 켜지던 62개의 화면은
  그대로다. 남은 16개: OpenGL 3(하지 않는다), 열 화면이 없는 앱 3, 그리고 아래 "아직 막는 것" 10.
- 새로 되는 앱 (F-Droid의 오픈소스 앱. 저장소에 넣지 않는다. 폰 모양 창의 Wine에서 첫 화면을
  보고, 누른 것은 적힌 만큼만 확인했다):
  - Crossword(`org.billthefarmer.crossword`): 위쪽 띠(제목, "⋮")가 나오고, 글자를 치면 맞는 낱말
    목록이 나온다. "⋮"를 누르면 메뉴(About, Theme, Dictionary)가 뜬다.
  - Hash Droid(`com.hobbyone.HashDroid`): 탭 셋이 나오고 탭을 누르면 넘어간다. 글을 넣고
    "Calculate"를 누르면 검사합이 나온다 ("hello"의 MD5가 맞다).
  - BMI Calculator(`com.zola.bmi`. 옛 지원 라이브러리의 조각을 쓴다): 몸무게·키를 넣고 누르면
    값과 설명이 나온다.
  - CEToolbox(`com.github.cetoolbox`): 탭 넷과 입력 칸들이 나온다 ("Calculate"는 보지 않았다).
  - Tuning fork(`io.github.poretsky.tuningfork`. AndroidX의 조각): 음 이름 목록이 나오고 누르면
    그 줄이 골라진다 (소리는 확인하지 못했다). 위쪽 띠의 제목이 어두운 바탕에 어두운 글자다.
  - Cubit(`de.taymaerz.cubit`): 화살표가 그려진 입체 퍼즐과 시계가 나온다. 눌러서 풀어 보지는
    않았다.
  - Open Chaos Chess: 메뉴가 나오고 "Solo Play"에서 판이 뜬다 ("Host Game"·"Join Game"은
    블루투스가 없어 할 수 없다).
  - 첫 화면만 본 것: WordleSolver, Signal Generator(손잡이 둘레의 배치가 틀리다), ChromaDoze,
    InkOrb·KidOrb(안내 화면), Voucher Calc, Notes, Editor, SubRead Overlay. Alarm Klock은 "+"를
    눌러도 시각 고르는 대화 상자가 뜨지 않는다.
- 위쪽 띠 (`android.widget.Toolbar`; 자바로 썼다): 왼쪽 그림 단추, 제목·작은 제목, 메뉴를 여는
  "⋮". 메뉴 항목을 띠에 그림으로 늘어놓지는 않는다 (모두 "⋮" 안에 있다).
  - 안드로이드 자체의 액션 바는 여전히 평소에 보이지 않는다. 앱이 그 띠를 뷰로 찾을 때에만
    (`findViewById`에 `android:id/action_bar`. `getIdentifier("action_bar", "id", "android")`로
    번호를 얻는다) 화면을 [띠, 내용] 두 줄로 다시 짜고 띠가 보인다.
  - `getActionBar()`는 화면마다 하나인 띠를 주고, 제목·작은 제목·넣은 뷰(`setCustomView`)를
    기억한다 (띠가 보이면 거기에 나온다). 나머지(단추, 탭, 내비게이션 방식)는 받기만 한다.
- 탭 (`TabHost`·`TabWidget`·`TabActivity`·`ActivityGroup`; 자바로 썼다): 탭 단추의 줄과, 고른 탭의
  내용만 보이는 자리. 탭의 내용은 뷰 번호, 앱이 만들어 주는 뷰(`TabContentFactory`), 또는 다른
  화면(`setContent(Intent)`)이다. 마지막 것은 그 화면(Activity)을 쌓지 않고 만들어
  (`screens::embed`: onCreate → onStart → onResume까지 부른다) 그 내용을 탭 안에 넣는다. 품긴
  화면은 그 뒤의 생명주기(onPause 등)와 뒤로 가기·메뉴 키를 받지 못한다.
- 자료 창구 (`ContentProvider`·`ContentResolver`·`ContentUris`·`UriMatcher`; 자바로 썼다): 메아리에는
  다른 앱이 없으므로, 앱이 매니페스트에 적어 둔 자기 창구(`<provider>`의 `authorities`)만 찾는다.
  창구는 처음 물을 때 만들어 `onCreate`를 부르고, 그 뒤로 `query`·`insert`·`update`·`delete`·
  `getType`·`openInputStream` 등을 그 객체에 바로 부른다. 지켜보는 것(`ContentObserver`)은 같은
  앱이 `notifyChange`를 부르면 메인 스레드에서 알려 준다. 그 밖의 주소(연락처, 사진첩 등)에는
  폰에 그 자료가 없을 때처럼 답한다: 찾으면 null, 고치면 0, 열면 `FileNotFoundException`.
  `file:` 주소는 앱 폴더 안의 파일을 연다. 폰과 달리 창구는 앱이 켜질 때가 아니라 처음 쓸 때 만든다.
  - 그 위의 것: `CursorAdapter`·`ResourceCursorAdapter`·`SimpleCursorAdapter`(커서를 목록에 잇기.
    그림 칸은 채우지 않는다), `Loader`·`AsyncTaskLoader`·`CursorLoader`·`LoaderManager`(번호마다
    하나를 만들어 시작하고 자료가 오면 알린다. 화면이 멈추고 다시 시작할 때 멈추고 잇지는 않는다).
- 날짜·시각 고르기 (`DatePicker`·`TimePicker`·`DatePickerDialog`·`TimePickerDialog`): 숫자 고르는
  상자(`NumberPicker`) 셋·둘이다 (폰의 달력·시계 모양은 없다). 시각은 언제나 24시간으로 보인다.
  `android.text.format.DateFormat`(24시간제라고 답하고, 모양 글자는 자바의 것으로 옮긴다).
- 찾기 창 (`SearchView`): 입력창 하나다. 글이 바뀔 때와 Enter를 누를 때 앱에 알린다. 접혀
  있다가 펴지는 모양은 없다. `SearchManager`는 찾기 설정을 물으면 null이다.
- 내용 밀기 (`View.scrollTo`·`scrollBy`·`getScrollX`·`getScrollY`): 앱이 직접 놓는 묶음이 내용을
  밀면 자식들이 그만큼 옮겨진 곳에 놓인다 (`ViewData.pan`. `View.layout`으로 놓은 자식만:
  메아리가 놓는 묶음(LinearLayout 등)에는 걸리지 않는다). `getLeft` 등은 밀기 전의 자리다.
  `computeScroll`을 재정의한 뷰에는 폰에서처럼 그릴 때마다 묻는다 (미는 움직임이 이어진다).
  쪽 넘기는 부품(ViewPager)이 이것으로 첫 쪽을 놓는다. 보이는 곳 밖은 잘라 내지 않는다.
- 화면 XML의 요소를 화면이 스스로 만들 기회 (`Activity.onCreateView`. 폰의 "숨은 공장"): 앱의
  공장 다음에 화면에 묻는다. 지원 라이브러리·AndroidX의 조각이 `<fragment>`와
  `FragmentContainerView`를 이 길로 받는다. 화면(Activity)은 이제 폰에서처럼 `ContextWrapper`다
  (`getBaseContext()`는 앱 전체의 Context).
- 베낀 `LayoutInflater`(`cloneInContext`)에는 공장을 한 번 더 끼울 수 있고, 새 공장에 먼저 묻고
  물려받은 공장에 그다음 묻는다 (폰과 같다. AndroidX의 조각이 이렇게 한다).
- 런타임이 Rust로 구현한 클래스에도 static 필드를 둘 수 있게 됐다: `View.ALPHA`·`TRANSLATION_X`·
  `SCALE_X`·`ROTATION` 등 뷰의 `Property` 상수 12개(`ObjectAnimator.ofFloat(view, View.ALPHA, …)`)와
  상태 묶음 상수 18개(`EMPTY_STATE_SET`, `PRESSED_ENABLED_STATE_SET` 등. 값은
  `dev.meari.android.ViewStatics`가 만든다).
- 인터넷 주소 (`java.net.URL`·`URLConnection`·`HttpURLConnection`과 예외 넷; 직접 썼다): 주소를
  조각으로 나누는 일은 하지만 메아리는 인터넷에 나가지 않는다. 이으려고 하면 그 컴퓨터를 찾지
  못했을 때처럼 `UnknownHostException`이 난다 (앱이 받을 수 있는 자바 예외다).
- 자바 기본 부품: AOSP의 `EnumSet`(과 `MiniEnumSet`·`HugeEnumSet`. 가져온 파일은 248개),
  `Class.getModifiers`(안쪽 클래스가 static인지는 바깥 객체를 쥐는 필드가 없는지로 어림한다)·
  `isAnonymousClass`·`isMemberClass`·`isLocalClass`(언제나 아니다)·`isEnum`, `Float.hashCode(값)`·
  `Double.hashCode(값)`.
- 받아 주는 것들 (하는 일은 없거나 적다): 안드로이드 자체의 숫자 셋(`android.R.integer`의 움직임
  길이), `android.util.Pair`·`ArrayMap`(넣은 차례를 기억하는 보통 표다: 자리 번호가 폰과 다르다)·
  `SparseLongArray`, `android.os.Trace`, `AccessibilityManager`(꺼져 있다)·
  `AccessibilityNodeProvider`, `NotificationListenerService`(알림이 오지 않는다),
  `AppWidgetProvider`·`AppWidgetManager`(놓인 위젯이 없다), `TelephonyManager`·`PhoneStateListener`
  (전화가 없다), `BluetoothAdapter`(없다: null), `BackupManager`, `OrientationEventListener`,
  `KeyCharacterMap`, `DragEvent`·`View.OnDragListener`·`OnScrollChangeListener`(부르지 않는다),
  `PathInterpolator`(조절점으로 만든 것은 셈이 진짜다), `Animatable`, `Display.getSize`,
  `Uri.getPathSegments`·`fromParts`·`decode`, `Resources`의 세 인자 생성자·`updateConfiguration`,
  `Context.getClassLoader`·`getNoBackupFilesDir`·`getCodeCacheDir`, `View.inflate`(static)·
  `getDisplay`·`getHandler`·`hasOnClickListeners`·`isLayoutRequested`(언제나 참)·`getBaseline`(−1)·
  `computeSystemWindowInsets`, `TextView.setCompoundDrawables…`(글자 곁의 그림은 그리지 않는다)·
  `getLayout`(null), `Paint.getFlags`·`setFlags`, `TypedArray.getChangingConfigurations` 등.
- 고친 것: 화면이 `ContextWrapper`가 되면서 테마를 찾는 길이 끝없이 돌던 것.
- 확인: 실제 앱(위)과, 받아 둔 97개를 다시 켜 본 것, 있던 테스트 전부. 이번에 새로 쓴 검사는 없다.
- 확인하지 못한 것: 자료 창구(앱이 자기 창구에 묻는 길이 실제로 도는 앱을 눌러 보지 않았다)와
  그 위의 Loader·커서 어댑터, 날짜·시각 고르는 대화 상자의 모양과 값, 찾기 창, 탭 안에 품긴
  화면이 여럿일 때, `View.ALPHA` 등으로 움직이는 것, ViewPager의 쪽 넘기기(끌어서 넘어가는지),
  `PathInterpolator`의 셈, `EnumSet`.
- 아직 막는 것 (받아 둔 앱이 멈추는 곳): `java.time`, `Map.putIfAbsent` 등 요즘 자바가 `Map`·
  `List`에 덧붙인 메서드(가져온 인터페이스에 없다), `ViewStub`(Equate: RecyclerView까지 갔다),
  주석을 읽는 리플렉션(EventBus), `VarHandle`, 파일 채널(`FileChannel`), XML 읽기의 다른 길
  (`javax.xml.parsers`), 보안 연결(`javax.net.ssl`: 인터넷을 쓰는 앱이다), `Paint.getTextLocales`
  (Blitz: Compose로 만든 앱이다), 동적 대리 객체(`InvocationHandler`로 보인다: liftmath).

### 움직임을 실제로 보이게 하기 (완료)
- 뷰의 모양 값이 이제 화면에 보인다: 비침(`setAlpha`), 옮기기(`setTranslationX`·`Y`, `setX`·`Y`),
  늘이기(`setScaleX`·`Y`), 돌리기(`setRotation`), 그 가운데 정하기(`setPivotX`·`Y`. 정하지 않으면
  뷰의 한가운데), 화면 XML의 `alpha`·`translationX`·`scaleX`·`rotation`·`transformPivotX` 등.
  그래서 `ViewPropertyAnimator`(`View.animate()`)와 `ObjectAnimator`로 뷰를 움직이는 것이 보인다.
  뷰의 자리와 크기(`getLeft`, `getWidth` 등)는 폰에서처럼 그대로이고 그려지는 모양만 달라진다.
- 하는 방법 (`android/shaped.rs`): 모양 값을 가진 뷰는 자기와 자식들을 "모양을 입히는 캔버스"에
  그린다. 이 캔버스가 자리·크기·비침을 바꿔 진짜 캔버스에 넘기므로 창(GDI)과 기록용 캔버스가
  똑같이 동작하고, 겹쳐 쓸 수 있다 (움직이는 뷰 안의 움직이는 뷰).
  - 네모(바탕)와 그림: 옮기고 늘이기만 했으면 그대로 옮겨 그리고, 비스듬히 돌렸으면 점으로 된
    그림으로 바꿔 넘긴다 (그림은 가장 가까운 점을 쓴다: 부드럽게 하지 않는다).
  - 글자: 창은 글꼴을 그 각도로 만들어 그린다 (`Canvas::draw_text_shaped`). 비치는 글자는 그
    자리의 화면을 베껴 그 위에 글자를 쓰고 그것을 비치게 덧칠한다. 돌리면서 비치는 글자는 그
    길이 없어 그대로 그리고, 4분의 1도 안 보일 만큼 비치면 그리지 않는다. 가로와 세로를 다르게
    늘인 글자는 세로 배수만 따른다 (글자 너비는 글꼴 그대로다).
  - 누른 자리: 뷰를 찾을 때와 터치를 건넬 때 모양 값을 거꾸로 풀어, 보이는 곳을 눌러야 눌린다
    (뒤집힌 시계는 뒤집힌 자리로 터치를 받는다).
- 옛 방식의 움직임 (`android.view.animation`; 자바로 다시 썼다): `AlphaAnimation`·
  `TranslateAnimation`·`ScaleAnimation`·`RotateAnimation`·`AnimationSet`이 16밀리초마다 지금의
  모양을 셈해 뷰에 걸어 둔다 (`ViewData.motion`. 뷰의 모양 값과 따로이고 그릴 때 합친다).
  미루는 시간, 되풀이·뒤집기, 빠르기 곡선(정하지 않으면 폰에서처럼 천천히 시작해 천천히 끝난다),
  끝난 뒤 남기기(`fillAfter`), 자기·부모 크기의 몫으로 적은 길이. 끝나면 모양을 거두고 알린다.
  `View.clearAnimation`·`getAnimation`. `AnimationUtils.loadAnimation`이 `res/anim`의 XML
  (`alpha`·`translate`·`scale`·`rotate`·`set`)을 읽는다.
- 안드로이드 버전별로 따로 둔 파일 (`layout-v17`, `drawable-v21` 등): 조건 없는 것과 "버전 N
  이상"뿐인 것들 가운데 메아리의 버전(API 23)에 맞는 가장 새 것을 고른다 (폰과 같다). 화면 XML에
  `rotation`처럼 나중에 생긴 속성을 적으면 빌드 도구가 그 속성을 버전별 파일에만 남기기 때문에,
  이것이 없으면 그런 속성이 아예 읽히지 않는다. 파일(화면, 그림, 색 등)만 이렇게 고르고, 값
  (스타일, 크기 등)은 지금처럼 조건 없는 것을 쓴다: 새 버전용 스타일은 안드로이드 자체의 스타일에
  기대는데 메아리에는 그것이 없다 (해 보니 AppCompat의 위쪽 띠가 납작해졌다).
- 확인:
  - 실제 앱 (폰 모양 창의 Wine): Simple Chess Clock과 Hayago의 위쪽 시계가 뒤집혀 나오고
    (마주 앉은 사람이 보게 돌려 둔 것), 뒤집힌 시계를 누르면 그쪽이 눌린다. Box Breathing의 흐린
    "Reset"과 Cat Hunt의 흐린 톱니가 흐리게 나온다.
  - 받아 둔 앱 가운데 움직임을 실제로 쓰는 장면을 찾지 못해, 저장소에 넣지 않는 시험용 화면을
    하나 만들어 돌려 봤다 (옮기며 나타나기, 서서히 사라졌다 돌아오기, 끝없이 돌기, 늘인 단추
    누르기, `animate()`). 창 없이 시각별 자리와 비침·알림의 차례를 보고, Wine 창에서 연속 캡처로
    도는 네모와 그 안의 글자를 봤다.
  - Rust 단위 테스트: 모양을 입히는 캔버스(옮기고 늘인 자리, 비침, 돌린 네모가 그림이 되는지,
    거꾸로 풀기와 잘라 내는 곳), 몫으로 적힌 값 읽기.
  - 받아 둔 97개를 다시 켜 봐서 전에 켜지던 62개가 그대로 켜지고, 달라진 화면은 위의 것뿐이다.
- 확인하지 못한 것: 진짜 윈도우에서 돌린 글자가 어떻게 보이는지 (Wine에서만 봤다), 실제 앱이
  쓰는 움직임 (위의 시험용 화면으로만 봤다), `AnimationSet` 안에 묶음이 또 든 경우, 움직임 XML의
  나머지 속성.
- 아직 없는 것: 3차원 돌리기(`setRotationX`·`Y`: 받기만 한다), 움직임 XML의 빠르기 곡선
  (`interpolator` 속성)과 묶음의 `shareInterpolator`, 화면이 넘어갈 때의 움직임
  (`overridePendingTransition`), 배치가 바뀔 때의 움직임(`LayoutTransition`), 밀어 볼 수 있는 곳 안에서 옮겨진 뷰가 보이는 곳 밖인지 따지기(자리로만
  따진다), 부모 밖으로 나간 부분 잘라 내기.

### XML 읽기, 앱이 직접 놓는 뷰 묶음, 움직임, 색의 흐름 (완료)
- 이것으로 **요즘 방식(AndroidX)으로 만든 앱이 처음으로 된다.** F-Droid의 오픈소스 앱이고
  저장소에 넣지 않는다. 폰 모양 창의 Wine에서 눌러 봤다:
  - Enchanted Fortress(`hr.kravarscan.enchantedfortress`. AppCompat으로 만든 차례제 게임): 메뉴 →
    "New Game"(이름 입력창, 난이도 고르는 상자) → "Start game" → 게임 화면이 뜨고, 일꾼 비율을
    바꾸는 단추와 "End turn"이 된다 (차례가 넘어가고 인구가 는다). 위쪽 띠(제목과 뒤로 가기
    화살표)는 AppCompat이 스스로 그린 것이다. 끝까지 해 보지 않았고, 다른 메뉴(Hall of Fame
    등)는 보지 않았다.
  - 그 뒤 새로 켜지는 앱들을 창에서 눌러 보며 고쳤다 (아래 "새로 켜지는 앱 눌러 보기").
- 받아 둔 97개를 창 없이 켜 봤을 때 오류 없이 켜지는 앱: 49 → 62. 전에 켜지던 앱 가운데 안
  켜지게 된 것은 없다.
- XML 읽기 (`org.xmlpull.v1.XmlPullParser`):
  - 앱의 XML 리소스 (`Resources.getXml`·`getLayout`·`getAnimation`; `android/xml.rs`, 자바의
    `XmlBlock`): 런타임이 XML 파일을 요소의 차례로 펴 주고 자바 쪽이 그 위를 걷는다. 걷는 동안
    그 자신이 지금 요소의 속성 묶음(`AttributeSet`)이다. 요소 사이의 글(TEXT)은 내주지 않고
    (리소스 XML에는 거의 없다), 줄 번호는 모른다 (−1).
  - 속성 묶음의 메서드들 (`getAttributeCount`·`getAttributeName`·`getAttributeValue`·
    `getAttributeNameResource`·`getAttributeResourceValue`·`getAttributeIntValue` 등).
  - 글로 된 XML (`android.util.Xml.newPullParser()`): AOSP가 쓰던 kXML의 파서를 그대로
    가져왔다 (MIT 라이선스. `docs/THIRD-PARTY.md`). 인터페이스 `XmlPullParser`와 그 예외는
    AOSP의 파일에 라이선스 머리말이 없어 직접 썼다. XML 쓰기(`XmlSerializer`), `org.w3c.dom`,
    SAX는 없다.
- 앱이 직접 놓는 뷰 묶음: 앱이 `ViewGroup`을 물려받아 `onMeasure`·`onLayout`에서 자식을 스스로
  재고 놓는 것 (AppCompat의 화면 틀, `ConstraintLayout` 같은 것이 모두 이 방식이다).
  - `View.measure(w, h)`(자식을 바로 잰다), `View.layout(l, t, r, b)`(자식을 그 자리에 놓는다),
    `ViewGroup`의 `measureChild`·`measureChildWithMargins`·`measureChildren`·
    `getChildMeasureSpec`, `generateLayoutParams`(화면 XML을 읽을 때 부모가 이것을 재정의했으면
    그 부모가 만든 `LayoutParams`를 자식에 단다)·`generateDefaultLayoutParams`·
    `checkLayoutParams`, `getMeasuredState`·`combineMeasuredStates` 등.
  - 이제 `super.onMeasure`는 그 자리에서 바로 잰다 (지금까지는 앱의 메서드가 돌아온 뒤에
    쟀다). 글자 너비를 재는 도구를 창이 런타임에 맡겨 두기 때문이다 (`canvas.rs`의
    `TextMeasure`. 창 쪽은 GDI, 창이 없으면 어림값).
  - `ViewGroup`을 곧바로 물려받고 아무것도 재정의하지 않은 묶음은 자식을 왼쪽 위에 겹쳐 놓는다.
  - 폰과 다른 점: 놓은 자리는 부모 안의 자리 그대로지만, 자식이 부모 밖으로 나가도 잘라 내지
    않는다. `requestLayout`이 어디까지 다시 재는지는 따지지 않고 그릴 때마다 전부 다시 잰다.
- 화면을 담는 틀과 창 (`Window`): `Window.setContentView`·`findViewById(android.R.id.content)`·
  `getDecorView`가 그 창을 가진 화면의 것을 준다 (AppCompat은 창에서 화면을 담는 틀을 찾아 그
  안에 자기 틀을 넣는다). `Activity.getTitle()`은 앱 이름이다.
- 움직임 (`android.animation`; 자바로 썼다): `ValueAnimator`(16밀리초마다 메인 스레드에서 값을
  바꾼다. 되풀이·뒤집기·멈춤), `ObjectAnimator`(뷰의 값은 바로, 다른 객체는 setter를 이름으로
  찾아 부른다), `AnimatorSet`, `AnimatorListenerAdapter`, `PropertyValuesHolder`, 값 셈하는 것
  셋, `View.animate()`(`ViewPropertyAnimator`).
  - 뷰의 투명도·옮김·늘임·돌림 값과 옛 방식의 움직임(`android.view.animation`)은 이때는 기억만
    했고 보이지 않았다. 그 뒤에 보이게 됐다 (아래 "움직임을 실제로 보이게 하기").
- 색의 흐름 (`Shader`: `LinearGradient`·`RadialGradient`·`SweepGradient`, `Paint.setShader`):
  도형을 칠할 때 점마다 색을 셈한다 (`pixmap.rs`의 `fill_polygons_shaded`). 끝을 넘은 곳의 세
  방식, 흐름에 건 변환(`setLocalMatrix`). 글자와 그림(`drawBitmap`)에는 걸리지 않고,
  그림으로 칠하기(`BitmapShader`)는 알림만 남긴다.
- 상태별 색 (`res/color`의 `<selector>`): `getColorStateList`가 XML을 읽어 항목들을 담고,
  `getColor`는 그 가운데 평소의 색을 준다 (지금까지는 "색이 아니다"라는 예외였다). 색에 적힌
  테마 값(`?attr/…`)은 맨 위 화면의 테마에서 찾는다. `View.getDrawableState()`는 켜져 있는지만
  담는다 (눌림 등은 없다).
- 받아 주는 것들 (하는 일은 없거나 적다): `OverScroller`·`Scroller`(셈은 하지만 끝에서 튕기지
  않는다), `EdgeEffect`, `ViewAnimator`·`ViewSwitcher`·`ViewFlipper`·`TextSwitcher`(움직임 없이
  바꿔 보인다), `ColorFilter`들(기억만 한다), `InsetDrawable`·`ScaleDrawable`·`DrawableContainer`,
  `Path.addRoundRect`, `StatFs`·`ActivityManager`(고정된 수를 답한다), `KeyguardManager`(잠겨 있지
  않다), `PersistableBundle`, `ComponentCallbacks`(부르지 않는다), `StateSet`, `Gravity`,
  `TypedArray.getValue`·`peekValue`(값의 종류는 어림한다), 뷰의 자잘한 메서드 수십 개
  (`setBackgroundTintList`, `OnAttachStateChangeListener`·`OnHoverListener`(부르지 않는다) 등).
- 고친 것: 화면 XML의 `ImageView`가 생성자에서 앱이 재정의한 `setImageResource`를 부르던 것
  (앱의 클래스가 아직 만들어지는 중이라 멈췄다).
- 확인: 실제 앱(위), Rust 단위 테스트 다섯(색의 흐름의 색과 되풀이, 변환의 거꾸로, 점마다 색을
  묻는 칠하기, 자식에게 주는 조건, 속성 값 읽기), 그리고 있던 테스트 전부 (재고 놓는 길을
  바꿨는데 테스트 앱들의 화면이 그대로다).
- 테스트 앱이 없어 확인하지 못한 것: 글로 된 XML 읽기(kXML. 돌려 본 적이 없다), 움직임의 값
  (`ValueAnimator`의 셈, `AnimatorSet`의 차례), 색의 흐름이 화면에 제 모양으로 나오는지,
  `ObjectAnimator`가 setter를 찾는 길, `OverScroller`의 셈, 상태별 색의 조건. AppCompat의 띠에
  달린 메뉴(점 셋)는 눌러 보지 않았다.
- 아직 막는 것 (받아 둔 앱이 멈추는 곳): `Toolbar`(4개. 안드로이드 자체의 액션 바를 뷰로 찾는
  앱들이다), OpenGL(3개: 하지 않는다), `TabActivity`(2), `View.ALPHA` 같은 뷰의 `Property`
  상수(2. 런타임이 Rust로 구현한 클래스에는 static 필드를 둘 수 없다), `java.time`, `java.net.URL`,
  `ContentProvider`, `SearchView`, `DatePickerDialog`, 주석을 읽는 리플렉션(EventBus),
  AndroidX의 `Fragment`·`ViewPager`. (이 가운데 `Toolbar`·`TabActivity`·`View.ALPHA`·
  `java.net.URL`·`ContentProvider`·`SearchView`·`DatePickerDialog`와 AndroidX의 조각은 그 뒤에 됐다:
  "남은 걸림돌 치우기".)

### 새로 켜지는 앱 눌러 보기 (완료)
- 위에서 새로 켜지게 된 앱 13개를 폰 모양 창의 Wine에서 띄워 눌러 보고, 틀린 것을 고쳤다.
  모두 F-Droid의 오픈소스 앱이고 저장소에 넣지 않는다.
- 되는 앱:
  - Cat Hunt(`io.github.xtratter.cathunt`. 고양이용 장난감): 물고기·새·벌레가 화면을 돌아다니고,
    건드리면 점수가 오른다. 위쪽의 그림 글자(발바닥, 톱니)는 네모로 나온다. 설정은 보지 않았다.
  - Enchanted Fortress: 더하기·빼기 단추에 −와 +가 나오고, 눌러서 일꾼 비율을 바꾸고 차례를
    넘기는 것을 창에서 봤다. 뒤로 가기 화살표에 색이 입혀진다.
  - uNote(`app.varlorg.unote`. 메모장): "Add note" → 글을 치고 "Save" → 목록에 나오고, 다시 켜도
    남는다. 찾기, 메모 지우기, 설정은 보지 않았다. 목록의 줄에 제목과 내용이 붙어 나온다.
  - Simple File Explorer: 앱의 공유 저장소(`sdcard`) 안을 폴더를 눌러 들어가고, 메뉴가 뜬다.
    파일 열기·복사는 보지 않았다.
  - Rete Clock(큰 글자 시계), NightLight(한 색으로 채운 화면): 첫 화면이 맞게 나온다.
  - SG AOD: 설정 화면이 나온다 (폰의 "항상 켜진 화면"을 다루는 앱이라 메아리에서는 할 일이 없다).
- 안 되는 종류로 확인된 것 (화면 전체가 스크립트로 된 웹 페이지): Karui, Keeply, King Pong,
  Breakout, PipePanic(서랍 메뉴는 뜨지만 게임은 웹 화면이다), luke.kfz(Cordova).
- 고친 것과 메운 것:
  - 켜고 끄는 단추(`CheckBox`·`Switch` 등)에 앱이 여백을 다시 정하면 표시가 글자를 덮던 것:
    폰에서처럼 표시의 자리만큼을 왼쪽 여백에 더한다 (`CompoundButton.setPadding`).
  - XML로 된 그릴 것: 돌려 그리기(`<rotate>`, `RotateDrawable`. 단계에 따라 도는 것은 없고
    언제나 처음 각도다), 줄 모양(`<shape android:shape="line">`).
  - `Canvas.getMatrix`·`setMatrix`·`concat`(지금 걸린 변환을 통째로 읽고 쓰기), `Path.addPath`
    (세 가지 꼴), `Canvas.drawOval(네 숫자)`.
  - 그림에 색 입히기: `Paint.setColorFilter`에 건 `PorterDuffColorFilter`가 `SRC_IN`·`SRC_ATOP`이면
    그 Paint로 그리는 그림(`drawBitmap`)이 그 색으로 칠해진다 (AppCompat의 그림들이 이 길로
    색을 입는다). 다른 거르개와 다른 방식은 기억만 한다. `ImageView.setColorFilter`와
    `Drawable.setColorFilter`·`setTint`는 여전히 받기만 한다.
  - Context 없이 만든 값 묶음(`Resources.obtainAttributes`, 붙이지 않은 테마)도 리소스를 찾는다
    (AppCompat이 벡터 그림을 읽다가 멈추던 곳).
  - `View.setPaddingRelative`·`getPaddingStart`·`getPaddingEnd`, `TextView.setMaxWidth`·
    `setMaxHeight`(받기만 한다).
  - `Log`에 예외를 함께 넘기면, 방금 잡힌 예외일 때 지나온 자리도 적는다.
- 확인: 위의 앱들(창에서), `pixmap.rs`의 단위 테스트 하나(색 입히기), 받아 둔 97개를 다시 켜 봐서
  전에 켜지던 앱이 그대로 켜지는지 (62개 그대로).
- 테스트 앱이 없어 확인하지 못한 것: `Canvas.concat`·`setMatrix`의 셈, `Path.addPath`의 옮긴 꼴,
  돌려 그리기의 각도가 다른 경우 (Enchanted Fortress의 그림 하나로만 봤다).

### 테마 값 읽기, 화면 공장, 리플렉션의 생성자, 자잘한 부품 (완료)
- 목표는 둘이었다: 요즘 방식(AndroidX)으로 만든 앱들의 다음 걸림돌을 치우는 것과, 가까운 앱을
  살리는 것. 앞의 것은 이때는 **아직 안 됐다**(그 뒤에 됐다. 위): AndroidX 앱은 여전히 하나도 켜지지 않는다 (걸림돌
  넷을 넘었고 다섯째에서 멈춘다. 아래). 뒤의 것으로 새로 되는 앱이 셋이다.
- 새로 되는 앱 (F-Droid의 오픈소스 앱. 저장소에 넣지 않는다. 폰 모양 창의 Wine에서 눌러 봤다):
  - Mobapp Game(`io.github.vipaol.mobapp.game`): 메뉴가 뜨고 "Play"를 누르면 길과 차가 그려지고,
    누르고 있으면 차가 달린다. 다른 메뉴(Levels, Editor 등)는 보지 않았다.
  - isUserAMonkey(`com.trianguloy.isUserAMonkey`): 안내 대화 상자와, 링크가 든 설명 화면이 뜬다.
    위쪽 그림 글자(이모지)는 네모로 나온다. 단추들은 눌러 보지 않았다.
  - DroidStress(`net.tlfoxhuman.droidstress`): 입력창과 단추가 뜨고 "Show blank screen"이 된다.
    "Start"(부하 걸기)는 눌러 보지 않았다.
  - 켜지지만 틀린 것: MK 61/54(`com.cax.pmk.ext`, 계산기)는 단추판이 나오지 않는다 (표의 여러 칸
    차지하기 `layout_span` 등). CryptoPass는 빈 화면이다. TrovePass·1toX는 스크립트로 된 웹 앱이다.
- 받아 둔 97개를 창 없이 켜 봤을 때 오류 없이 켜지는 앱: 41 → 49. 없는 클래스가 0개인 앱은
  28개 그대로다 (새로 받은 53개: 0개 7, 1~9개 10, 10~29개 13, 30개 이상 23).
- 테마 값 읽기 (`parts.rs`, 자바의 `Themes`): 지금까지 "없다"고만 답하던 테마가 앱의 리소스에
  적힌 값을 준다. Context마다 테마가 하나 있고(매니페스트에 적힌 스타일: 화면의 것, 없으면 앱의 것),
  `setTheme`·`Theme.applyStyle`·`ContextThemeWrapper`가 그 위에 스타일을 덧입힌다.
  `obtainStyledAttributes`는 폰과 같은 차례로 찾는다: 화면 XML의 속성 → XML의 `style` → 기본
  스타일(`defStyleAttr`이 가리키는 것, 없으면 `defStyleRes`) → 테마. 테마 속성을 가리키는 값
  (`?attr/…`)은 테마에서 다시 찾는다. `Theme.resolveAttribute`, `Resources.getValue`.
  - 폰과 다른 점: 안드로이드 자체의 테마(Theme.Material 등)가 정해 주는 값은 메아리에 없어서,
    앱의 테마가 거기서 물려받기만 한 값은 "없다"가 된다. 메아리의 기본 뷰(글자, 단추 등)는 여전히
    테마 값을 보지 않는다: 보이는 모양은 달라지지 않는다. `TypedValue`의 크기 값은 메아리만의
    모양이다 (소수점 아래 8비트).
- 화면 공장 (`LayoutInflater.Factory`·`Factory2`): 앱이 공장을 끼워 두면 화면 XML의 요소마다 먼저
  공장에 묻고, 공장이 뷰를 주면 그것을 쓴다 (`setContentView(int)`도 거친다). `LayoutInflater`는
  Context마다 하나다. `createView`(이름으로 뷰 만들기), `cloneInContext`.
- 리플렉션: 생성자(`Class.getConstructor`·`getDeclaredConstructor`·`getConstructors`,
  `Constructor.newInstance`), 메서드 목록(`getDeclaredMethod`·`getDeclaredMethods`·`getMethods`),
  `Method.getParameterTypes`·`getReturnType`·`getModifiers`, `Class.getPackage`(이름만)·
  `getCanonicalName`. 주석은 여전히 없다 (`getAnnotation`은 null). 런타임이 Rust로 구현한
  클래스의 메서드·생성자는 목록에 나오지 않는다.
- 자바 기본 부품: `java.util.zip`의 `CRC32`·`Adler32`(직접 썼다. 압축은 없다), `SecureRandom`
  (운영체제의 난수. `getrandom` 크레이트), AOSP의 `IdentityHashMap`(가져온 파일은 243개).
- 받아 주는 것들 (하는 일은 없거나 적다):
  - 액션 바: `getActionBar()`가 null 대신 "말을 받아 주기만 하는 띠"를 준다 (띠는 보이지 않는다.
    띠가 없다고 null을 기대하는 앱은 없었고, null이라서 멈추는 앱이 있었다. 그 뒤 앱이 띠를
    뷰로 찾으면 보이게 됐다: "남은 걸림돌 치우기").
  - 창에 일어난 일을 받는 것(`Window.Callback`): 화면(Activity)이 이것이고, 앱의 부품이 자기 것을
    끼우면 기억만 한다 (메아리는 일을 화면에 바로 전한다). `ActionMode`는 시작되지 않는다.
  - 움직임의 박자(`Choreographer`: 16밀리초 뒤에 부른다), 빠르기 곡선(`Interpolator`들: 셈은
    진짜다), `LayoutTransition`(받기만 한다), `ScaleGestureDetector`(알아채지 않는다).
  - `PopupMenu`(대화 상자로 뜬다), `ProgressDialog`(막대는 돌지 않는다), `ShapeDrawable`과 도형들,
    `RippleDrawable`(물결 없이 안의 것만 그린다), `ViewConfiguration`(고정 값), `Uri.Builder`
    (조각을 이어 붙인다), `Settings.Secure`·`Global`·`System`(무엇을 물어도 "없다"),
    `android.os.Process`, `LocaleList`, `ContentObserver`(알려 줄 쪽이 없다), `Context.
    getMainExecutor`·`getApplicationInfo`, `ActivityInfo`·`ApplicationInfo`의 나머지 필드(0이다),
    안드로이드 자체의 글자 13가지(`android.R.string.ok` 등. 영어), `View.findViewWithTag`·
    `isAttachedToWindow`, `Color.luminance`, `Canvas.getClipBounds`(언제나 그림 전체) 등.
- 고친 것: 꾸민 글(링크 등)에 빈 줄이 있으면 그 뒤의 꾸밈이 몇 글자씩 밀려 그려지던 것.
- (그 뒤 XML 읽기와 앱이 직접 놓는 뷰 묶음을 만들어 AndroidX 앱이 켜지게 됐다. 위.)
- AndroidX 앱이 넘은 걸림돌과 그때 멈추던 곳: 화면 공장 → 창 콜백·설정 값 → "Theme.AppCompat
  테마를 쓰라"(테마 값 읽기) → `Resources.getValue`·`TypedValue` → 지금은 `Resources.getXml`
  (XML 읽기 `XmlPullParser`: 6개가 여기서 멈춘다). 그 뒤에는 AppCompat이 자기 화면 틀을 짓는
  일이 남아 있다 (앱이 직접 배치하는 뷰 묶음: `ConstraintLayout`이 이미 "자식 뷰 넣기"에서
  멈춘다. `View.measure`·`layout`이 필요하다). 몇 걸음이 더 남았는지는 모른다.
- 그 밖에 아직 막는 것: `TabActivity`(2개. 탭마다 화면 하나를 품는 옛 방식), OpenGL(3개: 하지
  않는다), 움직임(`ValueAnimator`·`AnimatorListenerAdapter`·`AlphaAnimation`), `OverScroller`,
  `java.time`, `ContentProvider`, `DatePickerDialog`, `StatFs`, `SearchView`.
- 확인: 진짜 자바와 비교하는 검사 1개(`reflectionAndChecksums`: 생성자, 메서드 목록, 꾸러미 이름,
  검사합, `IdentityHashMap`, 보안용 난수. 검사는 70개가 됐다), `ui.rs`의 단위 테스트(빈 줄 뒤의
  줄이 글의 어디서 시작하는지), 실제 앱 셋(위).
- 테스트 앱이 없어 확인하지 못한 것: 테마 값 읽기와 화면 공장 (AndroidX 앱들이 이 부품들을 지나
  다음 걸림돌까지 간 것만 봤다: 값이 맞게 나오는지 따로 검사한 것은 없다), `PopupMenu`,
  `ProgressDialog`, `ShapeDrawable`, `Uri.Builder`, `Choreographer`의 박자(게임 하나가 이것으로
  돈다는 것만 봤다).

### 동시에 돌리는 부품, 약한 참조 (완료)
- 동시에 돌리는 부품 (`java.util.concurrent`): AOSP 6.0.1의 것 66개를 고치지 않고 가져왔다
  (65개는 퍼블릭 도메인, 하나는 Apache. 가져온 파일은 242개가 됐다). 폰과 같은 코드다.
  - 실행기: `Executor`·`ExecutorService`·`Executors`·`ThreadPoolExecutor`·
    `ScheduledThreadPoolExecutor`, `Future`·`FutureTask`·`Callable`, `ExecutorCompletionService`.
  - 잠금과 신호: `ReentrantLock`·`Condition`, `ReentrantReadWriteLock`, `Semaphore`,
    `CountDownLatch`, `CyclicBarrier`, `LockSupport`.
  - 값 하나씩: `AtomicInteger`·`AtomicLong`·`AtomicBoolean`·`AtomicReference`, 배열 셋,
    필드 고치개 셋(`Atomic…FieldUpdater`), `AtomicStampedReference` 등.
  - 모음: `ConcurrentHashMap`, `ConcurrentLinkedQueue`·`Deque`, `ConcurrentSkipListMap`·`Set`,
    `CopyOnWriteArrayList`·`Set`, 기다리는 줄들(`LinkedBlockingQueue`, `ArrayBlockingQueue`,
    `PriorityBlockingQueue`, `LinkedBlockingDeque`, `SynchronousQueue`, `DelayQueue`).
  - `TimeUnit`, `ThreadLocalRandom`, 관련 예외들.
  - 가져오지 않은 것: 일을 쪼개 나누는 부품(`ForkJoinPool`과 그 곁의 것들, `Phaser`,
    `LinkedTransferQueue`, `Exchanger`). 안드로이드 6.0 뒤에 생긴 것(`CompletableFuture`,
    `LongAdder`, `ConcurrentHashMap`의 `forEach`·`compute` 등)은 원본이 GPL 계열이라 없다.
- 그 밑 (`lowlevel.rs`, 직접 썼다): 이 부품들은 잠금 없이 "지금 값이 이것이면 저것으로 바꾼다"는
  연산(`sun.misc.Unsafe`의 compareAndSwap) 위에 지어져 있다. 메아리의 스레드는 한 번에 하나만
  돌고 네이티브 메서드 도중에는 차례가 넘어가지 않으므로, 그 연산은 "읽고, 같으면 쓴다"로
  충분하다. 자리 번호는 메아리만의 것이다 (객체는 필드의 번호, 배열은 칸의 번호). 메모리 주소를
  다루는 메서드들은 없다. 스레드 멈춰 두기(`park`·`unpark`)는 `Thread`가 `wait`·`notify`로 한다.
- 폰과 다른 점:
  - 스레드가 많아도 한 번에 하나만 돈다 (`Runtime.availableProcessors()`는 1). 실행기에 일을
    여럿 맡겨도 빨라지지 않는다. 결과와 순서의 규칙은 같다.
  - 메인 스레드가 `Future.get()`·`latch.await()` 등으로 기다리면 그 자리에서 다른 스레드들을
    돌린다. 깨워 줄 스레드가 없으면 멈춰 있지 않고 "서로를 기다리며…" 오류로 끝난다.
  - 앱 창을 닫을 때 실행기의 스레드들을 기다리지 않는다.
  - `Thread.getState()`는 시작 전·끝남·그 사이만 가린다 (기다리는 중에도 RUNNABLE).
- 약한 참조 (`java.lang.ref`; 직접 썼다): `WeakReference`가 가리키는 객체는 자바 필드가 아니라
  런타임이 따로 쥐고(`Native::Weak`), 쓰레기 수집은 그것을 따라가지 않는다. 표시가 끝난 뒤
  다른 데서 닿지 않은 객체를 가리키던 참조를 비우고(`Heap::clear_weak`), 줄(`ReferenceQueue`)이
  있으면 누가 줄을 들여다볼 때(`poll`·`remove`) 거기에 세운다.
  - `SoftReference`(무른 참조)는 비워지지 않는다: 메아리에는 메모리 한도가 없다.
  - `PhantomReference`는 `get()`이 언제나 null이고, 객체가 치워지면 줄에 선다.
  - `WeakHashMap`은 AOSP 것이다: 키를 아무도 쥐지 않으면 다음 수집 뒤에 그 줄이 사라진다.
  - `ReferenceQueue.remove()`로 기다리는 스레드는 50밀리초마다 깨어 다시 본다.
  - 수집은 조용한 때에만 도므로, 참조가 비워지는 때는 폰보다 늦을 수 있다. `finalize()`는
    여전히 부르지 않는다.
- 함께 메운 것:
  - `java.lang.Runtime`(직접 썼다): CPU 1개, 메모리 한도 없음(`maxMemory`는 가장 큰 수,
    `totalMemory`는 지금 객체들의 크기, `freeMemory`는 0). 끝날 때 돌릴 스레드
    (`addShutdownHook`)는 받아 두기만 하고 돌리지 않는다. 기계어 부품 읽기와 다른 프로그램
    실행은 오류다.
  - `java.lang.ClassLoader`(직접 썼다): 메아리에는 하나뿐이다. `loadClass`는 `Class.forName`과
    같고, 앱이 만든 클래스 받아들이기(`defineClass`)와 클래스 곁의 파일(`getResource`)은 없다.
    `Class.getClassLoader()`, `Thread.getContextClassLoader()`, `Class.forName(이름, 초기화, 로더)`.
  - `Field.getModifiers()`가 진짜 표시(`private`, `volatile` 등)를 준다 (DEX에 적힌 것. 런타임이
    Rust로 구현한 클래스의 필드는 여전히 public이라고만 안다). `java.lang.reflect.Modifier`(AOSP).
  - `Thread`의 스레드 묶음을 받는 생성자들(묶음은 쓰지 않는다. `getThreadGroup()`은 null),
    `join(밀리초, 나노초)`.
  - `core.dex`를 만들 때 D8의 `--min-api`를 24로 올렸다 (가져온 인터페이스에 본문 있는 메서드가
    생긴다).
- 확인: 진짜 자바와 비교하는 검사 5개(`testapps/corelib`: 값 하나씩 바꾸기, 잠금과 신호,
  실행기, 모음, 약한 참조. 검사는 69개가 됐다), 수집이 약한 참조를 비우고 줄에 세우는지와
  `WeakHashMap`의 줄이 사라지는지(`tests/gc.rs`). 전체 테스트를 수집 방식 셋으로 돌렸다.
- 이것으로 새로 되는 앱은 없다. 받아 둔 앱 가운데 요즘 방식(AndroidX)으로 만든 앱들이 여기서
  멈추던 것이 그다음 걸림돌로 넘어갔다 (53개 가운데 없는 클래스가 줄어든 앱 33개. 예: 18→11,
  36→21, 56→34, 98→75). 이제 그 앱들이 처음 멈추는 곳: `LayoutInflater.Factory2`(AndroidX 앱
  9개가 여기서 멈춘다), 움직임(`Interpolator`, `ValueAnimator`, `Choreographer`),
  `PopupMenu`(3), `TabActivity`(2), `android.os.Process`, `ContextThemeWrapper`,
  `Settings.Secure`·`System`, `Class.getPackage`, `SecureRandom`.
- 테스트 앱이 없어 확인하지 못한 것: 실제 앱이 쓰는 길에서 실행기와 약한 참조가 도는지
  (AndroidX 앱들이 이 부품들을 지나 다음 걸림돌까지 간 것만 봤다), `DelayQueue`,
  `ReentrantReadWriteLock`의 쓰는 쪽 기다림, 가로막기(`interrupt`)로 깨어나는 길.

### 글자 일부만 꾸미기, 그리기의 빈 곳 (완료)
- 이때부터 부품마다 테스트 앱을 새로 만들지 않는다 (사용자의 결정: 부품을 먼저 만들고 앱은
  나중에. 실제 앱이 중요하다). 확인은 실제 앱을 돌려 보는 것과 값싼 검사(진짜 자바와 비교하는
  검사, Rust 단위 테스트)로 한다.
- 이것으로 새로 되는 앱 (F-Droid의 오픈소스 앱. 저장소에 넣지 않는다. 폰 모양 창의 Wine에서
  눌러 봤다):
  - Giant Stopwatch(`omegacentauri.mobi.simplestopwatch`. 처음 조사 때 51/101로 가장 멀던 앱):
    화면 가득한 숫자가 뜨고 "Start"를 누르면 흐르고 "Stop"으로 멈춘다. 설정·메뉴·시계 방식,
    소리, 말하기(없다)는 보지 않았다. 톱니·줄 모양 단추의 그림에 색이 입혀지지 않는다.
  - AdNihilation(`com.trianguloy.adnihilation`): 설명 글과 아래쪽의 가짜 광고가 뜨고, "Load
    random ad"로 광고가 바뀌고, 광고를 끌면 점수가 오른다. 긁힌 자국이 제대로 보이는지는
    확인하지 못했다.
- 글자 일부만 꾸미기 (`android.text`의 `Spannable`·`SpannableString`·`SpannableStringBuilder`·
  `SpannedString`, `android.text.style`의 꾸밈들; 자바로 썼다): 글의 어느 자리부터 어느 자리까지에
  무엇이 붙었는지를 담는다. `TextView.setText`·`append`가 꾸밈 붙은 글을 받으면 런타임이 그릴 줄
  아는 꾸밈을 옮겨 두고(`Widget::Text`의 `spans`), 그릴 때 꾸밈이 바뀌는 자리마다 글을 토막 내
  그린다 (`ui.rs`의 `styled_pieces`). `getText()`는 앱이 준 그 글 객체를 돌려준다.
  - 그리는 꾸밈: 글자색(`ForegroundColorSpan`), 바탕색(`BackgroundColorSpan`), 크기
    (`RelativeSizeSpan`·`AbsoluteSizeSpan`), 밑줄(`UnderlineSpan`), 가운데 줄
    (`StrikethroughSpan`). 링크(`ClickableSpan`·`URLSpan`)는 파란 글자에 밑줄로 보인다.
  - 기억만 하는 꾸밈: 굵게·기울임(`StyleSpan`), 글꼴(`TypefaceSpan`), 위·아래 첨자, 글 사이의
    그림(`ImageSpan`), 탭 자리, 들여 쓰기. 처음 만나면 알림을 남긴다.
  - 폰과 다른 점: 링크를 눌러도 `onClick`이 불리지 않는다 (어느 글자가 눌렸는지 찾는 일이 없다).
    크기가 다른 글자가 섞이면 줄을 접는 자리는 기본 크기로 어림하고, 모든 줄의 높이가 가장 큰
    글자에 맞춰진다. 입력창(`EditText`)의 글에는 꾸밈이 붙지 않는다 (받기만 한다).
    `SpannableStringBuilder`에서 넣는 자리에 닿은 꾸밈은 넣은 글을 품지 않고, 글이 바뀌는 것을
    지켜보는 꾸밈(`TextWatcher`·`SpanWatcher`)은 부르지 않는다. `Html.fromHtml`은 여전히 꾸밈을
    버린다.
  - `InputFilter`(와 `LengthFilter`·`AllCaps`): `TextView.setFilters`는 글자 수 한도만 입력창의
    한도로 옮기고 다른 거르개는 부르지 않는다. `TextView.BufferType`은 가리지 않는다.
- 그리기:
  - 섞는 방식 (`Paint.setXfermode(PorterDuffXfermode)`, `Canvas.drawColor(색, 방식)`): 있는 곳·
    없는 곳을 가리는 열두 가지(`CLEAR`, `SRC`, `SRC_ATOP`, `DST_OUT` 등)와 색끼리 셈하는 다섯
    가지(`MULTIPLY`, `SCREEN`, `ADD`, `DARKEN`, `LIGHTEN`). `OVERLAY`는 덧칠이 된다. 도형을
    그릴 때 따르고, 그림(`drawBitmap`)과 글자를 그릴 때는 따르지 않는다.
  - 호 (`Canvas.drawArc`, `Path.arcTo`·`addArc`): 90도 이하의 토막마다 굽은 선 하나로 그린다.
  - `Matrix`(자바로 썼다): 옮기기·늘이기·돌리기·기울이기와 그 앞뒤 곱하기, 거꾸로, 점·네모
    옮기기. 원근은 없다. 그림을 행렬로 그리는 것은 아직 없다 (`Canvas.concat`·`setMatrix`는 그
    뒤에 됐다).
  - `Path`의 `transform`·`offset`·`computeBounds`(굽은 선은 조절점까지 넣어 넉넉하게 센다).
  - `Paint`의 `setTextScaleX`·`setUnderlineText`·`setStrikeThruText`(기억만 한다),
    `TextView.getPaint()`(글자 크기를 담은 새 `TextPaint`를 준다. 고쳐도 뷰는 바뀌지 않는다).
- 몸짓 (`GestureDetector`와 `SimpleOnGestureListener`; 자바로 썼다): 톡 치기, 두 번 치기, 길게
  누르기, 밀기, 튕기기. 튕기는 빠르기는 마지막 두 터치 사이의 빠르기로 어림한다.
- 화면의 `dispatchTouchEvent`: 앱의 화면이 재정의했으면 폰에서처럼 터치가 먼저 거기로 가고,
  앱이 `super`를 부르면 뷰들에게 간다 (대화 상자가 떠 있는 동안은 대화 상자가 바로 받는다).
- 화면을 담는 틀 (`findViewById(android.R.id.content)`): 폰에서는 화면마다 언제나 있는
  `FrameLayout`이다. 메아리는 앱이 찾을 때 처음 만들어 지금의 화면을 그 안으로 옮긴다 (찾지 않는
  앱의 화면은 틀 없이 그대로다). 그 뒤의 `setContentView`는 틀 안의 것만 바꾼다.
- 필드 리플렉션 (`java.lang.reflect.Field`; 자바로 썼고 밑은 `reflect.rs`):
  `Class.getDeclaredFields`·`getDeclaredField`·`getFields`·`getField`, `Field`의 `get`·`set`과
  타입별 읽고 쓰기, `getName`·`getType`·`getDeclaringClass`. 접근 제한(private 등)을 가리지 않고
  (`getFields`도 public이 아닌 것까지 준다), `getModifiers`는 static인지만 맞고, 필드에 붙은
  주석과 제네릭 타입은 모른다. 런타임이 Rust로 구현한 클래스의 필드는 static만 보인다.
- 그 밖: `PreferenceManager.setDefaultValues`(설정 화면 XML의 기본값을 저장소에 적는다),
  `StringBuilder.replace`, `Activity.startLockTask`(받기만 한다), `PackageManager.
  getInstallerPackageName`(null), `KeyEvent.getScanCode`(0).
- 확인: 실제 앱 둘(위), `ui.rs`의 단위 테스트(꾸밈이 바뀌는 자리에서 토막 나는지, 둘째 줄이 제
  자리의 꾸밈을 읽는지), `graphics.rs`(경로를 옮기고 돌린 뒤의 에워싸는 네모), `pixmap.rs`
  (섞는 방식 열일곱 가지의 결과, 다각형으로 지우기), 진짜 자바와 비교하는 검사에
  `StringBuilder.replace`를 더했다.
- 테스트 앱이 없어 확인하지 못한 것: `SpannableStringBuilder`에 글을 넣고 지울 때 꾸밈 자리가
  맞게 따라가는지, `Matrix`의 셈, `GestureDetector`의 두 번 치기·튕기기, 필드에 값 쓰기
  (`Field.set`), 호가 제 모양으로 그려지는지. 이것들은 실제 앱이 쓰는 길에서만 돌아 봤거나
  (AdNihilation의 꾸민 글·호·필드 읽기, Giant Stopwatch의 경로 옮기기·몸짓) 아예 돌지 않았다.

### 알림, 알람, 서비스, 방송 받기 (완료)
- 이것으로 Box Breathing(`dev.cosmoslab.boxbreathing`. F-Droid의 오픈소스 앱. 저장소에 넣지
  않는다)이 된다: 안내 대화 상자를 받아들이면 숨쉬기 화면이 나오고, "Start"를 누르면 네모를 따라
  점이 돌며 "In·Hold·Out"과 숫자가 바뀐다. 폰 모양 창의 Wine에서 눌러 확인했다. 설정 화면, 소리,
  도는 동안의 알림은 보지 않았다.
- 큰 원칙: **앱 창이 열려 있는 동안만** 돈다. 폰에서는 앱이 꺼져 있어도 안드로이드가 알람을
  울리고 서비스를 살려 두지만, 메아리에는 앱 창 말고 따로 도는 것이 없다. 창을 닫으면 서비스는
  끝나고(`onDestroy`를 부른다), 맞춰 둔 알람은 사라지고, 알림도 거둔다.
- 알림 (`Notification`과 `Builder`, `NotificationManager`, `NotificationChannel`): 앱이 알림을
  띄우면 런타임이 제목과 글을 적어 두고(`Runtime`의 `notifications`), 창이 그것을 윈도우의 알림으로
  띄운다 (`tray.rs`: 작업 표시줄 알림 영역에 앱 아이콘을 두고 말풍선을 띄운다. 윈도우 10·11은
  이것을 알림 센터의 알림으로 보여 준다). 알림을 누르면 앱 창이 앞으로 오고 알림에 달린 일
  (`contentIntent`)이 일어난다. 앱이 알림을 다 거두면 아이콘도 사라진다.
  - 보이는 것은 제목과 글뿐이다: 알림의 단추(action), 그림, 진행 막대, 묶음, 직접 꾸민 모양
    (`RemoteViews`), 소리·진동, 채널의 중요도는 받기만 한다.
  - 알림 영역의 아이콘은 하나라서, 알림이 여럿이면 가장 나중 것이 보이고 누르면 그것이 눌린다.
  - `areNotificationsEnabled()`는 true. 창 없이 돌린 앱(`--headless`)의 알림은 화면 내용 뒤에
    글로 나온다. 기록에는 "앱 알림: 제목 — 글"로 남는다.
- 나중에 할 일 (`PendingIntent`): 화면 열기·방송 보내기·서비스 켜기를 담아 두었다가 알림이
  눌리거나 알람이 울릴 때 한다. 같은 일을 다시 달라고 하면 같은 것을 준다 (`FLAG_UPDATE_CURRENT`,
  `FLAG_CANCEL_CURRENT`, `FLAG_NO_CREATE`, `FLAG_ONE_SHOT`).
- 알람 (`AlarmManager`): `set`·`setExact`·`setWindow`·`setRepeating`·`setAlarmClock` 등이 모두
  "그 시각에 메인 스레드에서 그 일을 한다"가 된다 (Handler의 예약이다. 손으로 돌리는 시계도
  따른다). 같은 일로 다시 맞추면 앞의 것을 대신하고, `cancel`은 거둔다. 창을 닫으면 사라진다는
  알림을 처음 한 번 남긴다. 컴퓨터를 깨우는 일(`RTC_WAKEUP`의 "깨우기")은 없다.
- 서비스 (`Service`, `IntentService`, `Binder`, `ServiceConnection`): 같은 앱의 서비스를 클래스로
  가리켜 켜고(`startService` → `onCreate` → `onStartCommand`), 끄고(`stopService`, `stopSelf`),
  잇는다(`bindService` → `onBind` → `onServiceConnected`. 이은 것이 다 풀리고 켜 둔 것도 아니면
  끝난다). 서비스는 따로 도는 프로그램이 아니라 메인 스레드에서 불리는 객체다 (폰에서도 같은
  프로세스의 서비스는 그렇다). `startForeground`는 그 알림을 "계속 떠 있는" 알림으로 띄운다.
  `IntentService`는 일을 스레드에서 하나씩 한다. 돌려준 값(`START_STICKY` 등)은 보지 않는다:
  되살릴 일이 없다.
- 방송 (`BroadcastReceiver`, `IntentFilter`): 앱이 자기에게 보내는 방송만 있다. `sendBroadcast`는
  메인 스레드의 다음 차례에, 클래스를 가리킨 것이면 그 받는 이를 새로 만들어, 아니면 코드로
  걸어 둔(`registerReceiver`) 것들 가운데 이름(action)이 맞는 것에 전한다. 받을 이가 없으면
  알림을 남긴다.
  - 안드로이드가 보내는 방송(전지, 화면 켜짐, 시각 바뀜, 부팅 끝 등)은 없다: 그런 것을 걸어
    두어도 오지 않고, `registerReceiver(null, …)`로 "지금 값"을 물으면 null이다.
  - 매니페스트에 적어 둔 받는 이(`<receiver>`의 `<intent-filter>`)는 읽지 않는다: 클래스를
    가리켜 보낸 것만 받는다. 차례대로 보내기(`sendOrderedBroadcast`)는 보통 방송처럼 보낸다.
    다른 앱과는 주고받지 못한다.
- `PowerManager`: 화면은 언제나 켜져 있다고 답하고, 깨워 두기(`WakeLock`)는 받기만 한다.
  `Icon`은 어디서 온 그림인지만 기억한다.
- 함께 메운 것 (Box Breathing이 찾던 것):
  - `java.nio.ByteBuffer`와 `Buffer`(직접 썼다): 자바 배열 위에 놓인 것만 (`allocate`, `wrap`,
    `allocateDirect`도 같은 것), 바이트 순서 둘, 자리로 읽고 쓰기, `slice`·`duplicate`·`compact`.
    다른 모양으로 보기(`asIntBuffer` 등)와 `IntBuffer`·`FloatBuffer` 등은 없다.
  - `java.util.function`의 인터페이스 24개(`Function`, `Consumer`, `Supplier`, `Predicate`,
    `IntFunction` 등. 직접 썼다): 람다가 구현할 메서드 하나씩만 있고 덧붙은 메서드(`andThen` 등)는
    없다. 스트림(`java.util.stream`)과 `Optional`은 여전히 없다.
  - 요즘 자바에 덧붙은 셈: `Math.floorDiv`·`floorMod`·`addExact`·`subtractExact`·`multiplyExact`·
    `toIntExact`, `Integer`·`Long`의 `hashCode(값)`·`sum`·`max`·`min`, `Boolean.hashCode(값)`,
    `Character.hashCode(값)`. 가져온 AOSP 클래스(안드로이드 6.0)에는 없는 것이라, 소스를 고치지
    않고 런타임이 그 클래스에 덧붙인다 (`Runtime::add_static_method`, `intrinsics.rs`).
  - 도움 기능(`View.AccessibilityDelegate`, `AccessibilityNodeInfo`): 받기만 한다.
    `Paint.setTypeface`(기억만 한다).
- 명령줄: `--notification`(가장 나중 알림을 누른다).
- 확인: `testapps/alarm`과 `crates/meari-runtime/tests/alarm.rs`(7개: 알림이 뜨고 누르면 화면이
  열리는지, 모두 거두기, 알람이 제때 한 번 울리고 거둬지는지, 되풀이 알람, 서비스가 방송을
  보내고 스스로 끝나는지, 이어 둔 동안만 사는 서비스, 앱을 닫으면 모두 끝나는지), 진짜 자바와
  비교하는 검사 1개(`testapps/corelib`의 `newerAdditions`: 내림 나눗셈, 넘침, 바이트 버퍼,
  람다용 인터페이스. 검사는 64개가 됐다), 진짜 창이 알림을 받아 알림 영역에 올리고 누름을 앱에
  전하는 길은 `tests/cli.rs`(윈도우 CI와 Wine. 누름은 창에 메시지를 직접 보내서 확인한다).
  Wine의 화면에 말풍선이 뜨는 것은 봤다.
- 확인하지 못한 것: 진짜 윈도우에서 알림이 어떻게 보이는지, 그 알림을 마우스로 눌렀을 때 앱에
  전해지는지 (Wine에는 작업 표시줄이 없어 말풍선을 눌러도 신호가 오지 않는다).
- 아직 없는 것: 앱 창이 닫힌 뒤의 알람·서비스, 알림의 단추와 그림, 알림이 여럿일 때 따로
  보이기, 안드로이드가 보내는 방송, 매니페스트의 받는 이 조건, 다른 앱과 주고받기, 홈 화면
  위젯(`AppWidgetProvider`), 빠른 설정 단추(`TileService`), `JobScheduler`·`WorkManager`.

### 자잘한 부품 한 묶음 (완료)
- 이것으로 화면이 뜨게 된 앱 (F-Droid의 오픈소스 앱. 저장소에 넣지 않는다. 폰 모양 창의
  Wine에서 첫 화면과 한두 번 누른 것까지만 봤다):
  - Hayago(`com.biotstoiq.hayago`, 바둑 시계): 시계 화면과 설정 화면이 뜬다. 단추의 기호 셋이
    네모로 나온다 (윈도우 글꼴에 없는 기호).
  - FS Assistant(`ru.henridellal.fsassist`): 목록이 뜬다. 항목을 눌러도 바뀌는 것이 없었다
    (공유 저장소의 파일을 읽으려는 앱으로 보인다. 확인하지 않았다).
  - Numeric riddle generator(`com.trianguloy.numericriddlegenerator`): 숫자 바퀴 넷과 안내
    대화 상자가 뜬다. 공유 저장소에 자기 폴더를 만들고 거기에 사용자가 넣은 파일을 읽는 앱이다
    (파일을 넣어 보지는 않았다).
  - Balance the Ball(`com.jeffliu.balancetheball`): 게임판이 뜨지만 기울여서 하는 게임이라
    (센서 없음) 할 수 없다.
- 권한 묻기 (`Activity.requestPermissions`): 사용자에게 묻지 않고, 폰에서처럼 메인 스레드의
  다음 차례에 `onRequestPermissionsResult`로 "모두 허락됨"이라고 답한다. 메아리는 앱을 앱
  폴더 안에 가둬 두고 권한이 지키는 것들(연락처, 위치, 카메라 등)이 아예 없어서다 (`checkSelfPermission`도
  전부터 허락됨이라고 답했다). 그래서 허락받은 앱이 그 기능을 쓰면 그 자리에서 "없는 기능"으로
  멈추거나 빈 결과를 받는다. `shouldShowRequestPermissionRationale`은 false.
- 공유 저장소 (폰의 "내 파일". `android.os.Environment`, `Context.getExternalFilesDir`·
  `getExternalCacheDir`·`getObbDir`): 앱마다 따로 둔다. 앱 폴더 안의 `sdcard` 폴더가 그 앱의
  공유 저장소이고, 앱은 그것을 폰의 경로(`/storage/emulated/0`, `/sdcard`, `/mnt/sdcard`)로
  본다. 그래서 앱은 이 컴퓨터의 다른 파일도, 다른 앱이 둔 파일도 보지 못한다 (폰과 다른 점:
  앱끼리 파일을 나누지 못한다). 사용자가 앱에 파일을 주려면 그 폴더에 넣는다 (관리 창의
  "저장 폴더 열기" → `sdcard`). 저장 폴더 없이 연 앱(테스트 등)에는 "없음"(`removed`)과
  null로 답한다. Numeric riddle generator가 이것으로 자기 폴더와 안내 파일을 만든다.
- 안드로이드 자체의 색 (`@android:color/…`, `android.R.color`의 28가지): 번호로 값을 안다
  (`meari-apk`의 `resources.rs`). 상태에 따라 달라지는 글자색은 평소의 색 하나로 답한다.
- `Context.getSystemService(Class)`: 아는 서비스 일곱 가지를 종류로 찾는다. 나머지는 null과 알림.
- `CountDownTimer`(자바로 썼다. Handler 위에서 돈다), `NumberPicker`(자바로 썼다. 폰의 바퀴
  대신 ▲ 값 ▼ 모양이고, 단추로 하나씩 바꾼다. 값을 직접 쳐 넣는 것과 길게 눌러 빨리 넘기기는
  없다), `Space`, 화면 XML의 `<view class="이름">`.
- `AlertDialog.Builder`의 `setView(int)`·`setAdapter`(어댑터의 줄을 한꺼번에 모두 만든다),
  `Intent.setPackage`(기억만 한다)·`putExtra(String, String[])`, `Bundle`의 글자·정수 배열,
  `View`의 `getSuggestedMinimumWidth`·`Height`, `resolveSize`·`resolveSizeAndState`·
  `getDefaultSize`, `generateViewId`, `ActivityNotFoundException`, `Class.isAssignableFrom`.
- 자바 기본 부품: AOSP에서 `BitSet`, `SecurityException`, `InstantiationException`, 주석의
  바탕(`java.lang.annotation`의 일곱)을 가져왔다 (가져온 파일은 169개가 됐다). `java.util.UUID`와
  `java.util.Base64`·`android.util.Base64`는 직접 썼다. `UUID.randomUUID`는 보안용 난수가
  아니라 `Random`을 쓰고, 이름으로 만드는 `nameUUIDFromBytes`는 없다. 주석은 클래스로만 있고,
  붙어 있는 주석을 읽는 리플렉션(`getAnnotation`)은 없다.
- 확인: 진짜 자바와 비교하는 검사 1개(`testapps/corelib`의 `smallUtilities`: 고유 번호,
  Base64, 비트 묶음 등. 검사는 63개가 됐다), `testapps/extras`와
  `crates/meari-runtime/tests/extras.rs`(8개: 서비스·색·저장소·Base64, `<view class>`와 그린
  색, 공유 저장소가 앱 폴더 안에만 생기는지, 권한 답이 다음 차례에 오는지, 타이머의 박자와 멈춤, 숫자 고르기, 어댑터 대화 상자).

### 창 가장자리, 그리기 직전 알림, 글꼴 치수, 진동 (완료)
- 목표였던 두 앱이 된다 (둘 다 F-Droid의 오픈소스 앱. 저장소에 넣지 않는다). 폰 모양 창
  (360×640)의 Wine에서 눌러 확인했다:
  - Ethic Notes(`org.jpi59.ethicnotes`): 메모장. "+"로 새 메모를 쓰고 저장하면 목록에 날짜와
    함께 나오고, 다시 켜도 남는다. 어두운 모양 바꾸기, 내보내기·가져오기, 잠금은 눌러 보지 않았다.
  - Signboard(`com.veszelovszki.signboard`): 글자를 화면 가득 보여 주는 앱. 길게 누르면(마우스
    오른쪽 단추) 글을 고치는 대화 상자가 뜬다.
- 창 가장자리 (`View.OnApplyWindowInsetsListener`, `WindowInsets`와 `Type`, `Insets`,
  `DisplayCutout`): 폰에서는 상태 막대·아래 단추·카메라 구멍이 차지하는 자리를 앱에 알려
  준다. 메아리의 앱 창에는 그런 것이 없으므로, 알려 달라고 한 뷰에 메인 스레드의 다음 차례에
  "모두 0"을 알린다 (앱이 이 알림에서 여백을 정하기 때문에 알리기는 해야 한다).
  `requestApplyInsets`는 다시 알린다. 파인 곳(`getDisplayCutout`)은 없다고 답한다.
  `WindowManager.LayoutParams`(`Window.getAttributes`·`setAttributes`)는 적은 값을 기억만 한다.
- 자리 잡음·그리기 직전 알림 (`ViewTreeObserver`; 자바로 썼다): 폰에서는 화면 전체에 하나지만
  메아리에서는 뷰마다 하나다 (`ViewData.observer`). 화면을 그릴 때마다 배치를 끝낸 뒤 화면에
  붙어 있는 뷰들의 것을 부른다 (`ui::notify_observers`): 그 뷰의 자리나 크기가 바뀌었으면(또는
  새로 맡겼으면) `OnGlobalLayoutListener`, 그리고 매번 `OnPreDrawListener`·`OnDrawListener`.
  알림을 받은 앱이 화면을 고쳤을 수 있어 그 뒤에 한 번 더 배치한다. 폰과 다른 점: 자리 잡음
  알림은 "그 뷰"의 자리가 바뀔 때만 온다 (폰은 화면 어디가 바뀌어도 온다).
  `onPreDraw`가 false를 돌려줘도 그리기를 건너뛰지 않는다. 화면에서 떼어 낸 뷰의 것은 부르지
  않는다. 초점·터치 방식·밀기 알림은 받기만 한다.
- 글꼴 치수 (`Paint.FontMetrics`·`FontMetricsInt`, `getFontMetrics`, `getFontSpacing`,
  `TextPaint`): 런타임에는 글꼴이 없어 어림값이다 (위로 글자 크기의 0.8배, 아래로 0.2배).
  `measureText`처럼 진짜 글꼴의 값과 조금 다르다.
- 진동 (`Vibrator`, `VibrationEffect`, `VibrationAttributes`): 컴퓨터에는 진동 장치가 없어서
  `hasVibrator()`는 false이고, 진동하라는 말은 알림만 남긴다. 잘못된 값(길이 0 등)은 폰에서처럼
  `IllegalArgumentException`이다.
- 그 밖:
  - `java.nio.charset`의 `Charset`·`StandardCharsets`(직접 썼다. 이름만 담는다)와
    `String.getBytes(Charset)`·`new String(bytes, Charset)`. 아는 인코딩은 지금까지와 같다.
  - `String.toUpperCase(Locale)`·`toLowerCase(Locale)`·`format(Locale, …)`: 언어를 보지 않는다.
  - `Throwable.getStackTrace`(언제나 빈 배열)·`setStackTrace`·`addSuppressed`·`getSuppressed`
    (받기만 하고 담아 두지 않는다).
  - `Context.getTheme()`: 테마 객체를 주지만 `resolveAttribute`는 언제나 "없다"고 답한다.
  - `Context.getContentResolver()`: 객체를 주지만 열라고 하면 `FileNotFoundException`이다.
  - `PackageManager.getLaunchIntentForPackage`(자기 앱만), `Drawable.setTint`(받기만 한다),
    `MarginLayoutParams.setMarginStart`·`End`, `View.postOnAnimation`, `TextView`의
    `setMinWidth`·`setMinHeight`, 그리고 받기만 하는 `setEllipsize`·`setMaxLines`·`setAllCaps`·
    `setLetterSpacing`·`setHintTextColor` 등.
- 확인: `testapps/edges`와 `crates/meari-runtime/tests/edges.rs`(6개: 가장자리 알림이 다음 차례에
  0으로 오는지, 자리가 바뀔 때만 자리 잡음 알림이 오는지, 그리기 직전 알림과 빼기, 글꼴 치수와
  인코딩과 자잘한 것들, 진동, 수집 뒤). 이 테스트 앱은 빌드에 쓰는 android.jar(API 23)에 없는
  새 API를 쓰므로, 그 모양만 적은 껍데기(`testapps/edges/stubs`)를 컴파일할 때만 쓴다.
- 아직 없는 것: 글이 넘칠 때 줄임표(`setEllipsize`)와 줄 수 한도(`setMaxLines`), 대문자로
  보이기(`setAllCaps`), 테마 속성 값, 진짜 글꼴 치수, 화면 전체에 하나인 `ViewTreeObserver`.

### 날짜, JSON, 격자 목록 (완료)
- 목표였던 Scribe4(`eu.veldsoft.scribe4`, GPL-3.0. 저장소에 넣지 않는다)가 된다: 시작 화면이
  5초 보이고 게임 화면으로 넘어가, 상대(친구·컴퓨터)를 고르고 판에 말을 놓으면 컴퓨터가 받아
  둔다. Wine의 창에서 눌러 확인했다. 도움말(글자 모양 목록)과 설정은 열어 보지 않았다.
- 날짜: AOSP의 `Date`·`Calendar`·`GregorianCalendar`·`SimpleTimeZone`·`SimpleDateFormat`·
  `DateFormat`·`DateFormatSymbols`와 그 곁의 것 16개를 그대로 가져왔다. 그 밑에서 ICU와 시간대
  자료에 기대던 것은 직접 썼다:
  - 시간대(`TimeZone`): 메아리에는 세계의 시간대 자료가 없다. 아는 것은 이 컴퓨터의 시간대
    (어느 시각에 UTC와 얼마나 차이 나는지를 윈도우에 묻는다. 여름 시간도 따른다. `chrono`
    크레이트), UTC·GMT, "GMT+09:00" 꼴, 그리고 여름 시간이 없는 26곳의 이름("Asia/Seoul" 등)
    뿐이다. 모르는 이름("America/New_York" 등)은 자바의 규칙대로 GMT가 되고 알림을 남긴다.
    이 컴퓨터의 시간대의 이름은 알 수 없어 "GMT+09:00" 꼴로 부른다. 시간대의 이름을 글로
    쓰는 서식(`z`)도 그 꼴이다. 손으로 돌리는 시계에서는 언제나 UTC다.
  - 언어별 이름과 모양(`libcore.icu.LocaleData`): 달·요일 이름, 오전·오후, 날짜·시간의 기본
    모양은 영어(미국식)와 한국어만 있다. 다른 언어를 물으면 영어로 답한다. 한 주의 시작은
    언제나 일요일이다.
  - `Locale.getDefault()`는 지금까지처럼 영어(미국)다: 윈도우의 언어 설정을 따르지 않는다.
    그래서 언어를 적지 않은 `SimpleDateFormat`은 달 이름을 영어로 쓴다.
- 숫자 서식: `NumberFormat`·`DecimalFormatSymbols`는 AOSP 것, `DecimalFormat`은 직접 썼다
  (AOSP 것은 ICU에 기댄다). 모양("#,##0.00", "0.###", "#,##0%", 음수 모양 따로, "0.00E0"),
  반올림 방식, 읽기(`parse`), 큰 수(`BigDecimal`·`BigInteger`). 실수는 실제로 담긴 값 그대로를
  반올림해 요즘 자바와 같은 결과가 나온다. 숫자는 언제나 0~9로 쓰고, 자릿수 맞춤("*")·유효
  숫자("@")·묶음 크기 둘("#,##,##0")은 없다. `Currency`는 몇 나라의 돈만 안다.
- JSON: AOSP의 `org.json`(`JSONObject`·`JSONArray`·`JSONTokener`·`JSONStringer`·`JSONException`)을
  그대로 가져왔다. 폰과 같은 코드라 동작도 같다.
- 격자 목록(`GridView`; 자바로 썼다): 목록처럼 항목을 한꺼번에 모두 만들고, 한 줄에 N개씩
  같은 너비로 늘어놓는다. `numColumns`(너비에 맞추기 포함)·`columnWidth`·`horizontalSpacing`·
  `verticalSpacing`. 남는 자리는 언제나 칸들이 똑같이 나눠 갖는다(`stretchMode`는 기억만 한다).
  한 줄의 칸들은 높이가 저마다다 (폰에서는 줄마다 같다).
- `SimpleAdapter`(와 `ViewBinder`): 이름표 붙은 값 묶음들을 화면 XML 하나에 채워 보여 준다.
- 그 밖:
  - `Object.clone()`: `Cloneable`인 보통 객체의 얕은 복사 (지금까지는 배열만 됐다). 런타임이
    속을 따로 쥔 객체(뷰, 그림 등)는 아직 안 되고 이름을 담은 오류로 멈춘다.
  - `Class.forName(이름)`·`getSimpleName`·`cast`, `Enum.valueOf(Class, 이름)`, `EnumMap`,
    `java.lang.reflect.Array`의 `getLength`·`get`.
  - `Html.fromHtml`(꾸밈은 버리고 글과 줄 나눔만 남긴다)·`TextUtils.htmlEncode`, `Spanned`.
  - 매니페스트에 화면마다 적어 둔 값(`<meta-data>`): `PackageManager.getActivityInfo`·
    `ActivityInfo.metaData`, `ComponentName`, `Activity.getComponentName`.
  - 처음 화면의 `getIntent()`는 폰에서처럼 "앱을 켰다"(`ACTION_MAIN`)는 Intent다 (지금까지는
    null이었다). `Activity.setIntent`.
  - 화면 XML의 `<WebView>`(꾸러미 이름 없이 적은 것), 크기로 적은 XML 속성을 자바 뷰가 읽기.
- 확인: 진짜 자바와 비교하는 검사 5개(`testapps/corelib`: 날짜 쓰기, 날짜 읽기, 달력 셈과
  시간대, 숫자 서식, JSON. JSON은 진짜 자바에 없어서 기대 결과를 만들 때 같은 소스를 함께
  컴파일한다), `testapps/diary`와 `crates/meari-runtime/tests/diary.rs`(6개: 격자의 칸과 자리,
  칸을 눌러 달력 셈, 합계와 백분율과 날짜 읽기, JSON으로 저장하고 다시 읽기, 깨진 파일,
  자잘한 것들과 수집 뒤).
- 확인하지 못한 것: 진짜 윈도우에서 이 컴퓨터의 시간대가 맞게 나오는지 (이 작업 환경과 Wine의
  시간대는 UTC라서, 시간대가 다른 컴퓨터에서의 동작은 보지 못했다).
- 아직 없는 것: 세계의 시간대 자료, 다른 언어의 달·요일 이름, `java.time`, `MessageFormat`·
  `ChoiceFormat`, `android.text.format.DateFormat`·`DateUtils`, `DatePicker`·`TimePicker`,
  `SimpleCursorAdapter`, 격자의 줄 높이 맞추기.

### 웹 화면 (글 위주의 문서만; 완료)
- `android.webkit.WebView`는 브라우저가 아니다. 메아리에는 웹 엔진이 없어서, 이것은 글 위주의
  문서(도움말, 라이선스, "About" 같은 것)를 읽는 뷰다: 런타임(`android/html.rs`)이 HTML을
  문단들로 풀고, 자바 쪽(`core/java/android/webkit/WebView.java`)이 문단마다 글자 뷰를 만들어
  세로로 쌓고 밀어 본다. 요즘 앱에 흔한 "화면 전체가 웹 페이지인 앱"은 이것으로 되지 않는다.
- 되는 것:
  - 글의 구조: 제목(`h1`~`h6`, 크기가 다르다), 문단, 줄 바꿈, 목록(점·번호, 겹친 것은 들여
    씀), 인용(들여 씀), 그대로 둔 글(`pre`), 가로줄, 가운데 맞춤, 글자색(`font color`,
    `style="color"`), 문서의 바탕색·글자색(`body`), 글자 참조(`&amp;`, `&#65;` 등), 문서 제목.
  - 그림: 앱 안의 PNG(`file:///android_asset/…`)와 문서에 박힌 PNG(`data:`). 읽지 못하는
    그림은 대신 적어 둔 글(`alt`)로 보여 준다.
  - 링크: 문단을 누르면 그 안의 링크로 간다 (여럿이면 어느 것인지 대화 상자로 묻는다).
    문단 전체가 링크 하나이면 파란 글자다. 상대 주소를 푼다.
  - 여는 길: 앱 안의 문서(`loadUrl("file:///android_asset/…")`), 앱이 준 글(`loadData`,
    `loadDataWithBaseURL`; base64 포함), `data:` 주소, 꾸밈없는 글(`text/plain`, `.txt`).
  - 지나온 문서: `canGoBack`·`goBack`·`goForward`·`reload`·`clearHistory`.
  - 앱이 듣는 것: `WebViewClient`의 `shouldOverrideUrlLoading`(앱만의 주소 가로채기)·
    `onPageStarted`·`onPageFinished`·`onReceivedError`, `WebChromeClient`의 `onReceivedTitle`·
    `onProgressChanged`. 폰에서처럼 부른 쪽이 돌아간 뒤에 온다.
  - `WebSettings`: 글자 크기(`setTextZoom`, `setDefaultFontSize`)만 쓰고 나머지는 기억만 한다.
- 안 되는 것 (알림을 남기거나 그냥 무시한다):
  - 스크립트 전부: `<script>`는 건너뛰고, `setJavaScriptEnabled`·`addJavascriptInterface`·
    `evaluateJavascript`·`loadUrl("javascript:…")`은 알림만 남긴다.
  - 스타일시트(`<style>`, `class`), 글꼴·굵기·기울임, 표의 칸 맞추기(칸은 한 줄에 띄어 쓴다),
    입력 양식, 문서 안의 자리로 가기(`#이름`), 확대·축소.
  - 인터넷 주소: 메아리는 인터넷에 나가지 않는다. 열라고 하면 "열 수 없습니다" 문서를 보여
    주고 `onReceivedError`를 부른다. 링크로 누른 바깥 주소는 앱이 듣는 것(`WebViewClient`)을
    달지 않았으면 폰에서처럼 다른 앱을 여는 일이 된다 (알림만 남긴다).
  - 쿠키(`CookieManager`는 비어 있다고 답한다), 내려받기, `shouldInterceptRequest`.
- 깨진 HTML, 잘린 HTML에서 멈추지 않는다: 모르는 것은 넘어가고 닫히지 않은 것은 끝에서
  닫힌 셈 친다.
- 확인: `html.rs`의 단위 테스트(문서 풀기, 목록·링크·그림, 글자 참조와 색, 글자마다 자른
  HTML과 이상한 조각들에서 패닉하지 않는지), `testapps/web`과
  `crates/meari-runtime/tests/web.rs`(6개: 문단의 순서·색·그림과 스크립트가 안 보이는지, 링크로
  오가기와 돌아가기, 앱이 가로채는 주소, 없는 문서·인터넷 주소의 오류 문서, 앱이 준 글과
  글자 크기, 수집 뒤). 캡처는 `docs/screenshots/web.png`.
- 이 일로 "켜지지 않는 앱"의 본보기는 카메라를 쓰는 `testapps/camera`로 바꿨다.

### 화면 조각 (완료)
- `android.app`의 `Fragment`·`FragmentManager`·`FragmentTransaction`·`DialogFragment`·
  `ListFragment`를 자바로 직접 썼다 (`core/java/android/app`. 실제 일은 `FragmentManagerImpl`과
  `BackStackRecord`가 한다).
- 화면(Activity)의 생명주기를 따라 움직인다: 런타임(`screens.rs`의 `lifecycle`)이 화면의
  메서드를 부를 때마다 그 화면의 조각들을 같은 상태로 옮긴다 (올라갈 때는 화면이 먼저,
  내려갈 때는 조각이 먼저). 조각의 차례: onAttach → onCreate → onCreateView → onViewCreated →
  onActivityCreated → onStart → onResume, 그리고 거꾸로.
- 넣기·바꿔 넣기·빼기·숨기기·보이기·떼기·붙이기. `commit()`은 폰에서처럼 메인 스레드의 다음
  차례에 일어나고 `commitNow()`·`executePendingTransactions()`는 바로 일어난다.
  `addToBackStack`으로 쌓아 둔 바꾸기는 뒤로 가기(또는 `popBackStack`)가 하나씩 되돌리고,
  다 되돌린 뒤에야 화면이 닫힌다. 밀려난 조각은 뷰만 없앤 채 남았다가 돌아온다.
- 화면 XML의 `<fragment android:name=…>`, 조각 안의 조각(`getChildFragmentManager`), 조각이
  옵션 메뉴에 더하는 항목, 조각이 연 화면의 결과(`startActivityForResult` → 그 조각의
  `onActivityResult`), 인자(`setArguments`), 이름으로 만들기(`Fragment.instantiate`).
- `DialogFragment`: `onCreateDialog`가 만든 대화 상자(또는 `onCreateView`의 뷰를 담은 대화
  상자)를 띄운다. 사용자가 닫으면 조각도 빠진다.
- 폰과 다른 점, 없는 것: 넘어가는 움직임(애니메이션)은 받기만 한다. 상태 저장·되살리기
  (`onSaveInstanceState`, 화면이 다시 만들어질 때 조각 되살리기)는 화면과 마찬가지로 없다.
  `setRetainInstance`는 받기만 한다. AndroidX의 조각(`androidx.fragment.app`)은 앱이 자기
  안에 담아 오는 것이라 따로 만들지 않았다. `PreferenceFragment`, `FragmentPagerAdapter`·
  `ViewPager`는 없다. 조각 안의 조각이 쌓아 둔 것은 뒤로 가기가 되돌리지 않는다.
- 확인: `testapps/pages`와 `crates/meari-runtime/tests/pages.rs`(6개: include·merge의 자리와
  번호, 조각의 생명주기 순서와 뒤로 가기, 숨기고 보이기, 대화 상자 조각, 메뉴와 결과 받기,
  수집과 닫기).

### 데이터베이스 (완료)
- 밑에서 일하는 것은 폰에서처럼 진짜 SQLite다 (`rusqlite` 크레이트에 담긴 SQLite 소스를 함께
  빌드한다. SQLite는 저작권이 없는 공개 코드다). 그래서 SQL 문법과 파일 형식이 폰과 같고,
  파일도 같은 자리(`<앱 폴더>/databases/이름`)에 생긴다. 폰에서 가져온 데이터베이스 파일도 읽힌다.
- 자바 쪽은 직접 썼다 (`core/java/android/database`): `SQLiteDatabase`(`execSQL`, `rawQuery`,
  `query`, `insert`·`update`·`delete`·`replace`와 겹칠 때 방식, 트랜잭션(겹쳐 열기 포함), 판 번호,
  `compileStatement`), `SQLiteOpenHelper`(처음 만들기·판 올리기·내리기), `SQLiteStatement`,
  `SQLiteQueryBuilder`, `Cursor`·`AbstractCursor`·`MatrixCursor`·`CursorWrapper`, `ContentValues`,
  `DatabaseUtils`(일부). `Context`의 `openOrCreateDatabase`·`getDatabasePath`·`deleteDatabase`·
  `databaseList`. 런타임 쪽 창구는 `android/db.rs`.
- 오류는 자바 예외다: 틀린 명령·망가진 파일은 `SQLiteException`, 표의 조건을 어기면
  `SQLiteConstraintException`, 열 수 없으면 `SQLiteCantOpenDatabaseException`.
- 폰과 다른 점: 찾은 줄들은 찾을 때 한꺼번에 가져와 들고 있는다 (아주 많은 줄을 찾으면
  느리고 메모리를 쓴다). 글 비교 방식 `LOCALIZED`·`UNICODE`는 글자 번호순이다. 미리 쓰기
  기록(WAL)은 켜지 않는다. 앱이 닫지 않고 버린 데이터베이스는 열린 채 남는다 (64개까지).
  커서가 바뀐 것을 알려 주는 일(`ContentObserver`, `requery`가 다시 찾기)은 없다.
- 아직 없는 것: 다른 앱과 자료 주고받기, `SQLiteDatabase.query`의 취소, Room(AndroidX).
  (앱이 자기 자료 창구에 묻는 `ContentProvider`·`ContentResolver`와 커서를 목록에 잇는
  `CursorAdapter`·`SimpleCursorAdapter`는 그 뒤에 됐다: "남은 걸림돌 치우기".)
- 확인: `testapps/ledger`와 `crates/meari-runtime/tests/ledger.rs`(6개: 넣고 고치고 지우기와
  정수·실수·바이트들이 그대로 나오는지, 묶음의 확정과 되돌리기, 오류가 자바 예외인지, 다시
  켜도 남는지와 파일이 진짜 SQLite 파일인지, 망가진 파일, 수집 뒤에도 도는지).

### 큰 수, 정규식, 객체 저장, 격자 배치 (완료)
- 목표였던 RPN(`com.ath0.rpn`, GPL-3.0. 저장소에 넣지 않는다)이 된다: 처음 켜면 라이선스
  대화 상자가 뜨고, 받아들이면 계산기가 나온다. 숫자를 쌓고 셈하고(7 ENTER 8 × → 56.00,
  √ → 7.48), 껐다 켜도 쌓인 값이 남는다. 폰 모양 창(360×640)의 Wine에서 눌러 확인했다.
  안 되는 것: 앱이 가져온 글꼴(단추의 기호 몇 개가 네모로 나온다), 진동.
- 큰 수: AOSP의 `BigInteger`·`BigDecimal`(과 `MathContext`·`RoundingMode` 등 10개)을 그대로
  가져왔다. 그 밑에서 실제 셈을 하던 OpenSSL 자리는 직접 썼다: 자바 쪽 `java.math.BigInt`가
  값을 2의 보수 바이트들로 들고, 셈은 Rust(`bigint.rs`, `num-bigint` 크레이트)가 한다.
- 정규식 (`java.util.regex`; 자바로 직접 썼다): `Pattern`·`Matcher`·`MatchResult`·
  `PatternSyntaxException`, 그리고 `String`의 `matches`·`replaceAll`·`replaceFirst`와 정규식이
  필요한 `split`. 찾는 일은 Rust(`regex.rs`, `fancy-regex` 크레이트)가 한다: 묶음과 이름 붙인
  묶음, 되돌아 보기(`\1`), 앞뒤 살피기, 게으른·욕심 많은 되풀이가 된다. 자바와 다른 점:
  - `Matcher`는 처음 `find()`할 때 맞는 곳을 모두 찾아 둔다. 찾을 범위 좁히기(`region`),
    `hitEnd`·`requireEnd`는 없다.
  - 대소문자 무시(`CASE_INSENSITIVE`)는 언제나 유니코드 글자까지 본다 (자바는 따로 켜야
    한다). 여러 줄 방식의 줄 끝은 `\n`만 본다. `$`는 글의 맨 끝만 맞는다 (자바는 마지막 줄
    바꿈 앞도 맞는다). `\p{javaLowerCase}` 같은 자바만의 이름, `\G`, `\h`, `\R`은 없다.
  - 문법이 틀리면 `PatternSyntaxException`이지만 틀린 자리(`getIndex`)는 알려 주지 못하고,
    자바가 틀렸다고 하는 것 가운데 받아 주는 것이 있다 (`a{2,1}` 등).
  - 끝없이 되돌아가는 정규식은 멈추지 않는 대신 `IllegalStateException`으로 끝난다.
- 객체 저장 (`ObjectOutputStream`·`ObjectInputStream`; 자바로 직접 썼고 밑은 `serial.rs`):
  `writeObject`·`readObject`와 `DataOutput`·`DataInput`의 메서드들. 저장되는 모양은 메아리만의
  것이라, 진짜 자바나 폰이 쓴 파일과는 주고받지 못한다 (앱이 자기가 쓴 것을 다시 읽는
  데에는 문제없다).
  - 닿는 객체를 모두 적는다: `Serializable`인 객체의 필드(`transient`는 빼고), 배열, 문자열,
    enum, `Class`. 같은 객체는 한 번만 적혀서 함께 쓰던 객체와 고리가 그대로 되살아난다.
    깊이 들어가지 않고 하나씩 적으므로 긴 연결 목록도 된다.
  - 저장 방법을 스스로 정하는 클래스(`writeObject`·`readObject`가 있는 것: `ArrayList`,
    `HashMap`, `TreeMap` 등 컬렉션 대부분)는 그 메서드를 부르지 않고 속을 통째로 적는다
    (`transient` 필드와, 그 속에 든 `Serializable` 아닌 마디 객체까지). 그래서 앱이 만든
    클래스의 `writeObject`·`readObject`·`readResolve`도 불리지 않는다. 되살릴 때 생성자도
    부르지 않는다.
  - `Serializable`이 아닌 것을 만나면 `NotSerializableException`, 깨진 내용을 읽으면
    `StreamCorruptedException` 등 자바 예외다 (런타임이 멈추지 않는다).
  - 없는 것: `Externalizable`, `serialVersionUID` 확인, `defaultWriteObject`·`putFields`
    (부르면 `NotActiveException`), 클래스의 필드가 바뀐 뒤 옛 파일 읽기(없는 필드는 버리고
    새 필드는 0이다).
- 격자 배치 (`GridLayout`): `rowCount`·`columnCount`·`orientation`, 자식의 `layout_row`·
  `layout_column`·`layout_rowSpan`·`layout_columnSpan`·`layout_gravity`(채우기 포함). 번호를
  정하지 않은 자식은 적힌 순서대로 빈칸을 채운다. 칸의 크기는 그 칸에 든 자식들로만
  정해진다: 남는 자리를 칸들에 나눠 주기(`layout_columnWeight` 등)와 기본 여백은 없다.
  코드로 만든 `GridLayout.LayoutParams`·`Spec`도 없다.
- 가로로 밀어 보기 (`HorizontalScrollView`): 끌거나, 세로로 밀 것이 없는 자리에서 휠을
  굴리면 밀린다. `fillViewport`(내용이 작으면 보이는 곳만큼 늘이기)는 세로·가로 모두 된다.
- 앱이 정하는 크기: 앱의 뷰가 `onMeasure`를 재정의했으면 잴 때마다 부른다.
  `super.onMeasure(w, h)`는 조건만 적어 두었다가 앱의 메서드가 돌아온 뒤에 재고(재는 데에
  창의 글꼴이 필요하다), `setMeasuredDimension(w, h)`는 그 크기로 정한다. 그래서 `onMeasure`
  안에서 `super` 뒤에 읽은 `getMeasuredWidth()`는 지난번 값이다. 앱이 자식을 직접 재는
  `child.measure()`는 없다.
- 배치 규칙 가운데 폰과 맞춘 것:
  - 내용이 없는 뷰(맨 `View`, 앱이 만든 뷰)는 "내용만큼"이어도 쓸 수 있는 자리를 다 차지한다.
  - `LinearLayout`에서 몫(weight)을 가진 자식이 있으면 자리가 모자랄 때 그 자식들이
    줄어든다 (긴 글이 든 대화 상자에서 글이 줄어들고 단추는 남는다). 길이 0에 몫만 가진
    자식은 부모의 길이가 정해져 있지 않으면 내용만큼이 된다.
  - 대화 상자의 글이 길면 밀어 가며 읽는다.
- 창이 초점을 얻고 잃는 알림: 화면이 처음 자리를 잡은 뒤, 그리고 대화 상자가 뜨고 사라질
  때와 다른 화면에 가려질 때 `Activity.onWindowFocusChanged`를 부른다.
- 그 밖: `TextView`의 `setWidth`·`setHeight`·`getTextSize`·`setTextSize(단위, 크기)`·
  `getLineHeight`(어림값), `ClipDescription`, `CharSequence.charAt`, `StringBuilder`의
  `insert` 몇 가지. 창 없이 돌린 앱(`--headless`)도 끝날 때 폰처럼 차례로 닫는다
  (`onPause`에서 저장하는 앱이 저장한다). 명령줄의 `--size 너비x높이`.
- 확인: 진짜 자바와 비교하는 검사 5개(`testapps/corelib`: 큰 정수, 큰 소수, 반올림 방식,
  정규식, 저장했다 되살리기), 저장된 내용을 바이트마다 망가뜨려 읽어도 자바 예외로만 끝나는지
  (`tests/gc.rs`), 틀린 정규식·끝없는 정규식이 자바 예외인지, `testapps/stack`과
  `crates/meari-runtime/tests/stack.rs`(6개: 격자의 자리와 크기, 셈과 쉼표 넣기, 초점 알림
  뒤의 표시창, 가로로 밀기, 저장하고 되살리기와 깨진 파일, 수집 뒤에도 남는지).

### 대화 상자와 설정 화면 (완료)
- 목표였던 Simple Chess Clock(`com.chessclock.android`, GPL-3.0. 저장소에 넣지 않는다)이
  된다: 두 시계가 번갈아 흐르고, 멈추고, "Reset both clocks?" 대화 상자로 되돌리고, 설정
  화면에서 시간·방식 등을 바꾸면 저장되고, "About" 대화 상자를 밀어 가며 읽는다. Wine의
  창에서 직접 눌러 확인했다. 안 되는 것: 진동. (위쪽 시계를 뒤집어 놓는 `rotation` 속성은 그 뒤에 됐다.)
- Dodge의 "Preferences"도 열리고 값이 저장된다. "Select Background..."(사진 고르기)는
  다른 앱을 여는 일이라 알림만 남긴다.
- 대화 상자 (`android.app.Dialog`, `AlertDialog`와 `Builder`; 자바로 썼다): 내용은 보통
  뷰들로 만들고, 런타임이 맨 위 화면 위에 어둡게 덮고 가운데에 그린다 (`screens.rs`의
  `DialogWindow`, `ui::render_overlays`). 떠 있는 동안에는 맨 위 대화 상자만 입력을 받고,
  바깥을 누르거나 뒤로 가기를 하면 취소된다. 제목, 글, 목록(하나 고르기 포함), 단추 셋,
  직접 넣은 뷰, 화면 XML(`setContentView(int)`). Activity의 `showDialog(int)`·
  `onCreateDialog`·`onPrepareDialog`·`dismissDialog`·`removeDialog`. 화면이 닫히면 그
  화면이 띄운 대화 상자도 사라진다.
- 잠깐 뜨는 알림 (`Toast`): 화면 아래쪽에 글자 상자로 뜨고 2초(길게는 3.5초) 뒤에 사라진다.
  한 번에 하나만 보인다. 윈도우의 알림과는 잇지 않았다.
- 설정 화면 (`android.preference`; 자바로 썼다): `PreferenceActivity`의
  `addPreferencesFromResource`가 `res/xml`을 읽어 항목을 만들고(항목마다 폰에서처럼
  `(Context, AttributeSet)` 생성자. 앱이 만든 항목 클래스도 된다) 밀어 볼 수 있는 목록으로
  보여 준다. 항목: `Preference`, `PreferenceCategory`, `CheckBoxPreference`,
  `SwitchPreference`, `ListPreference`, `EditTextPreference`, `RingtonePreference`.
  `dependency`(다른 항목이 꺼져 있으면 못 누름), `defaultValue`, 바뀔 때·눌릴 때 알려 주기.
  값은 기본 설정 저장소(`<패키지>_preferences.xml`)에 적힌다. 켜고 끄는 항목은 네모 표시
  대신 "켜짐"·"꺼짐" 글자로 보여 준다. `EditTextPreference`의 대화 상자에는 입력창(`EditText`)이
  들어간다.
- 배치: `RelativeLayout`(부모의 모서리·가운데, 형제의 옆·위·아래·같은 선에 맞추기. 글자
  밑줄(baseline) 맞추기는 없음), `ScrollView`(세로로 넘치는 내용을 마우스 휠이나 끌기로
  민다. 끌기는 8픽셀을 넘게 움직여야 시작되고, 그 뒤에 떼는 것은 클릭이 아니다. 보이는
  곳 밖은 `Canvas::clip`으로 잘라 그리지 않는다). 가로로 미는 것, 미는 막대, 관성은 없다.
- 그 밖: XML의 `onClick`(화면의 메서드를 이름으로 부름), `width`·`height` 속성,
  `View.setClickable`·`performClick`, `ViewGroup.removeAllViews` 등, `Resources.getStringArray`.
  클릭은 폰에서처럼 위에 놓인 뷰가 받지 않으면 그 아래에 깔린 뷰로 넘어간다.
- 명령줄: `--drag X1,Y1,X2,Y2`, `--wheel X,Y,칸`. 창은 `WM_MOUSEWHEEL`을 받는다.
- 확인: `testapps/settings`와 `crates/meari-runtime/tests/settings.rs`(대화 상자의 대답,
  목록 고르기, 알림이 사라지는 때, 설정 값이 파일에 적히고 다시 읽히는지, 휠·끌기, 닫은
  화면의 대화 상자가 수집으로 지워지는지), 진짜 창이 휠·끌기 메시지를 받는 길은
  `tests/cli.rs`(윈도우 CI와 Wine). 캡처는 `docs/screenshots/settings.png`.
- 아직 없는 것: `ProgressDialog`·날짜 고르기 등 다른 대화
  상자, 여러 개 고르기 목록, `PreferenceFragment`, 설정 화면 안의 설정 화면.

### 일반 앱을 위한 부품 (완료)
- 이것으로 진짜 앱 셋이 새로 된다 (모두 F-Droid의 오픈소스 앱. 저장소에 넣지 않는다):
  - Expression Evaluator (`dudeofx.eval`): 식을 치고 Enter를 누르면 결과가 목록에 쌓인다.
  - Patolli (`ru.henridellal.patolli`): 말판 놀이. 혼자(컴퓨터와) 또는 둘이 하고, 주사위를
    굴리고 말을 옮긴다. 설정(이름 바꾸기, 색 고르기)과 도움말 화면도 열린다.
  - Page (`com.page.bizzle`): 메모장. 쓴 글이 저장되고, 메뉴로 글자 크기 바꾸기·복사·
    지우기를 한다. "Share"와 "Source code"는 다른 앱을 여는 일이라 알림만 남긴다.
  폰 모양 창(360×640)의 Wine에서 눌러 확인했다. 캡처(직접 만든 테스트 앱)는
  `docs/screenshots/widgets.png`.
- 새 뷰는 자바로 썼다 (`core/java/android/widget`): 스스로 그리는 뷰(`onDraw`)와 터치를
  받는 뷰(`onTouchEvent`)를 위한 길을 그대로 쓴다. 런타임(Rust)은 그 밑을 받친다: 뷰의
  최소 크기, 그림 바탕, 꼬리표(`setTag`), 코드로 만든 `LayoutParams`.
  - 목록: `ListView`, `ArrayAdapter`·`BaseAdapter`, `Spinner`(누르면 대화 상자로 펼침),
    `ListActivity`. 목록은 항목을 한꺼번에 모두 만들어 세로로 쌓고 밀어 본다 (폰처럼
    보이는 것만 만들지 않는다. 항목이 수천 개면 느리다). 앱이 알리지 않고(`notifyDataSetChanged`
    없이) 어댑터를 바꿔도 다음에 목록을 건드릴 때 알아챈다. 하나·여러 개 고르기.
    안드로이드 자체의 줄 모양(`simple_list_item_1` 등)은 비슷하게 만든 것이다.
  - 켜고 끄는 단추: `CheckBox`, `RadioButton`·`RadioGroup`, `ToggleButton`, `Switch`.
  - `ImageView`·`ImageButton`(그림을 자리에 맞춰 늘이거나 줄임), `ProgressBar`(끝을 모르는
    것은 돌지 않는다), `SeekBar`(끌어서 값 바꾸기).
- 그림: APK 안의 PNG를 읽는다 (`png` 크레이트. `BitmapFactory`, `getDrawable`, `src`·
  `background` 속성). 화면 밀도별로 여러 장이면 기준(160dpi) 이상에서 가장 가까운 것을
  골라 기준 크기로 줄인다. XML로 된 그릴 것: `<shape>`(색·둥근 모서리·테두리·색의 흐름),
  `<selector>`(지금은 조건 없는 항목만 보인다: 눌린 모습 등 상태별 그림은 아직),
  `<layer-list>`(장마다 크기와 놓을 자리), `<inset>`, `<vector>`(선과 굽은 선으로 적힌
  그림: 경로 문법 전부, 묶음의 옮기기·늘이기·돌리기, 칠·테두리. 잘라 내기와 색의 흐름은
  없다. Simple Chess Clock의 단추 그림이 이것이다). 9-patch는 보통 그림처럼 늘인다.
  JPEG는 없다.
- 옵션 메뉴: 메뉴 키(윈도우의 메뉴 키. 명령줄은 `--keydown menu`)를 누르면 항목들이 대화
  상자로 뜬다. `onCreateOptionsMenu`·`onPrepareOptionsMenu`·`onOptionsItemSelected`,
  메뉴 XML(`MenuInflater`), 딸린 메뉴, 숨긴·꺼 둔 항목. 항목의 그림과 화면 위의 액션 바는
  없다. 뷰를 길게 눌러 여는 메뉴(context menu)도 없다.
- 길게 누르기: 0.5초 넘게 누르고 있다가 떼거나, 마우스 오른쪽 단추를 누른다
  (`OnLongClickListener`, 목록의 `OnItemLongClickListener`).
- 클립보드: 앱의 `ClipboardManager`가 윈도우의 클립보드다 (글자만). 입력창에서 Ctrl+C는
  그 입력창의 글 전체를 복사하고 Ctrl+V는 커서 자리에 붙인다.
- 화면 XML의 `style` 속성(물려받은 스타일 포함), `LayoutInflater`, 코드로 만든
  `LayoutParams`(`setLayoutParams`·`getLayoutParams`. 앱이 필드를 고치면 다음 배치에
  반영된다), `addView`의 나머지 꼴, `getLeft`·`getLocationOnScreen` 등 자리 묻기.
- 그 밖: 매니페스트의 앱 클래스(`Application`. 첫 화면보다 먼저 `onCreate`), `AsyncTask`
  (일마다 스레드를 하나씩 쓴다), `TypedArray`, `SparseArray`들, `Build`, `PackageManager`
  (자기 앱의 판 이름·번호만), `AssetManager`(assets 폴더의 파일), 크기·정수 배열·복수형
  리소스, `getString(id, 값들)`. AOSP에서 `Hashtable`·`Vector`·`Stack`·`Timer`·`TimerTask`를
  더 가져왔다.
- `RelativeLayout`이 내용만큼만 커지는 것이어도 부모의 끝에 붙는 자식은 폰에서처럼 쓸 수
  있는 자리의 끝에 붙는다.
- 확인: `testapps/widgets`와 `crates/meari-runtime/tests/widgets.rs`(13개: 단추들, 목록,
  막대 끌기, 고르는 상자, 그림의 점 색, 벡터 그림, 도형 바탕, 스타일, 메뉴, 복사·붙여넣기, 길게
  누르기, AsyncTask, 코드로 바꾼 크기, 수집 뒤에도 남는지), 입력창의 Ctrl+C·Ctrl+V
  (`tests/memo.rs`), 윈도우 클립보드를 거치는 길(`clipboard.rs`의 테스트. 윈도우 CI와 Wine),
  깨진 PNG에서 패닉하지 않는지.
- 아직 없는 것: `RecyclerView` 등 AndroidX,
  액션 바, 상태별 그림(눌린 모습), 그림에 색 입히기(`setColorFilter`), 글꼴
  바꾸기(`Typeface`는 받기만 한다), `Matrix`, 제스처(`GestureDetector`),
  다른 앱 열기. (`GridView`와 날짜는 그 뒤에 됐다.)

### 소리 (완료)
- 앱이 내는 소리는 런타임 안에서 하나로 섞인다 (`audio.rs`의 `Mixer`. 44.1kHz, 스테레오,
  16비트). 소리 하나하나는 "목소리"다: 점들을 담고, 틀고, 멈추고, 크기·빠르기·되풀이를
  정한다. 안드로이드의 소리 부품은 모두 그 위에 자바로 썼다 (`core/java/android/media`).
- 창은 앱이 처음 소리를 낼 때 윈도우의 소리 장치를 열고(`speaker.rs`: waveOut), 메시지를
  처리하는 사이사이에 다음 20밀리초씩을 가져가 줄에 세운다. 그래서 소리는 0.1초쯤 늦게
  들리고, 메인 스레드가 오래 일하는 동안에는 끊길 수 있다. 장치가 없으면 소리 없이 간다.
- 가져가는 창이 없으면(테스트, `--headless`, 장치가 없는 컴퓨터) 소리는 런타임의 시계에
  맞춰 흘러간다: 들리지는 않지만 길이만큼 시간이 지나면 끝나고, 앱은 끝났다는 알림을 받는다.
- `AudioTrack`: 앱이 만든 점들을 그대로 튼다. 한 번 담아 두는 방식과 계속 이어 쓰는 방식.
  이어 쓰는 방식의 `write`는 폰에서처럼 버퍼가 차 있으면 소리가 나가 자리가 날 때까지
  기다린다 (그래서 소리를 만드는 스레드가 소리의 빠르기에 맞춰 돈다). 16비트·8비트·실수.
- `SoundPool`: 효과음을 미리 풀어 두고 겹쳐 튼다. `MediaPlayer`: 소리 파일 하나를 튼다
  (파일을 통째로 풀어 들고 있는다. 길이, 자리 옮기기, 되풀이, 다 틀었을 때 알림).
  읽는 형식은 WAV와 Ogg Vorbis(`lewton` 크레이트)다. MP3·AAC·MIDI는 없고, 이름을 알리며
  실패한다. 인터넷 주소와 동영상도 없다.
- 벨소리(`Ringtone`): 폰의 벨소리 파일이 없어서, 무엇을 고르든 메아리가 만든 종소리 하나가
  난다. 설정 화면의 벨소리 항목은 "소리 없음"과 "메아리 종소리" 가운데 고른다. Simple Chess
  Clock의 시간이 다 됐을 때 소리가 이것이다.
- 신호음(`ToneGenerator`): 전화기 단추 소리 16가지와 삑 소리 몇 가지. 소리 크기
  (`AudioManager`): 종류별 크기는 없고 이 앱의 소리 전체가 커지고 작아진다 (윈도우의 소리
  크기는 건드리지 않는다). 소리 다툼(audio focus)은 언제나 "써도 된다"고 답한다.
- 없다고 답하는 것: 글 읽어 주기(`TextToSpeech`는 준비하지 못했다고 알린다), 소리 키우는
  효과(`LoudnessEnhancer`는 받기만 한다).
- 확인: `audio.rs`의 단위 테스트(섞기, 되풀이, 이어 쓰기, 깨진 WAV), `testapps/sound`와
  `crates/meari-runtime/tests/sound.rs`(6개: 섞인 소리의 점들을 직접 가져가 신호음의 높이,
  효과음이 겹치면 커지는지, Ogg 파일의 길이와 끝 알림, 이어 쓰기가 1초 걸리는지, 크기),
  진짜 창에서 도는지는 `tests/cli.rs`(윈도우 CI와 Wine).
- 확인하지 못한 것: 소리가 스피커에서 실제로 들리는지. 이 작업 환경과 CI에는 소리 장치가
  없어서 장치를 여는 데 실패하는 길만 돌았다. 진짜 윈도우 PC에서 들어 봐야 한다.
- 아직 없는 것: MP3 등 다른 형식, 녹음(`AudioRecord`·`MediaRecorder`), 소리 효과
  (`audiofx`), `AudioTrack`의 구간 되풀이와 자리 알림, 앱이 놓아주지 않고 버린 소리 치우기
  (목소리는 512개까지), 창을 작게 접었을 때 소리 멈추기.

### 입력창 (완료)
- `EditText`: 키보드로 친 글자가 커서 자리에 들어간다. 글자를 보여 주는 뷰(`Widget::Text`)에
  입력 상태(`Edit`)가 붙은 것이고, 일은 `android/edit.rs`가 한다.
- 글자가 들어오는 길은 둘이다. 창이 알려 주는 "친 글자"(`App::text`. 윈도우의 `WM_CHAR`)와
  키(`App::key`: Backspace, Delete, 좌우 방향키, Home, End, Enter). 창은 키 하나에 두 가지를
  다 보내므로(Enter는 키이면서 글자 `\r`), 제어 문자는 글자 쪽에서 버리고 글자 키는 키
  쪽에서 넣지 않는다. 한글은 윈도우의 입력기가 조합을 끝낸 글자를 `WM_CHAR`로 보내 준다.
- 앱이 고치는 길(`setText`, `append`, `getText()`가 돌려주는 `Editable`의 `insert`·
  `delete`·`replace`·`clear`)과 사용자가 치는 길이 모두 `edit::replace` 하나를 거치고,
  `TextWatcher`는 어느 길이든 같은 알림(바뀌기 전, 바뀐 뒤 두 번)을 받는다.
- 한 줄짜리(`singleLine`, 글자가 아닌 `inputType`, "여러 줄"이 아닌 글자 `inputType`)는
  Enter가 줄을 바꾸지 않고, 자리보다 긴 글은 커서가 보이게 옆으로 밀린다. 여러 줄짜리는
  Enter가 줄을 바꾸고 너비를 넘으면 접히며, 줄이 늘면 뷰가 커진다. Enter는
  `OnEditorActionListener`가 있으면 먼저 거기에 알린다 (`imeOptions`의 동작 번호와 함께).
- `inputType`: 숫자(부호·소수점 허용 여부 포함)와 전화번호는 해당 글자만 받고, 비밀번호는
  점으로 가려 보여 준다. `maxLength`, `hint`(비어 있을 때 흐린 안내 글).
- 초점: 입력창은 따로 정하지 않아도 키 입력을 받는다. 누르면 그 입력창이 초점을 갖고
  커서가 누른 자리에서 가장 가까운 글자 사이로 간다 (글자 너비는 그릴 때만 알 수 있어
  다음 그리기에서 옮긴다). 화면의 첫 입력창은 폰에서처럼 처음부터 초점을 갖는다.
  화면 XML의 `<requestFocus/>`. 커서는 초점을 가진 입력창에만 그려지고 깜박이지 않는다.
- 화면 키보드는 없다: `InputMethodManager`는 띄우고 내리라는 말에 "한 일이 없다"고 답한다.
- 자리는 런타임 안에서 글자(유니코드 문자) 수로 세고, 자바와 주고받을 때 UTF-16 단위로
  바꾼다.
- 그 밖: `android.text`의 `Editable`(폰과 달리 `Appendable`은 아님)·`TextWatcher`·
  `InputType`·`TextUtils`(일부), `EditorInfo`. 명령줄의 `--type 글자`와 키 이름
  `backspace`·`delete`·`home`·`end`.
- 확인: `testapps/memo`와 `crates/meari-runtime/tests/memo.rs`(커서 자리, 지우기, 끼워 넣기,
  숫자만 받기, 글자 수 한도, 여러 줄, 누른 자리로 커서 옮기기, `Editable`로 지우기, 수집 뒤
  알림), 진짜 창이 `WM_CHAR`를 받는 길은 `tests/cli.rs`(이모지처럼 메시지 둘로 오는 글자
  포함. 윈도우 CI와 Wine). Wine의 창에 키보드로 영문자·한글을 쳐서 확인했다 (`xdotool`이
  글자를 바로 보내는 것이라, 윈도우 한글 입력기로 조합하는 것은 확인하지 못했다).
  캡처는 `docs/screenshots/memo.png`.
- 아직 없는 것: 글자 골라 두기(범위 선택. `setSelection(a, b)`는 커서를 `b`에 둔다.
  그래서 Ctrl+C는 입력창의 글 전체를 복사한다), 위아래 방향키로 줄 옮기기, 조합 중인 한글을 입력창 안에 보여 주기(조합
  창은 윈도우가 따로 띄운다), 커서 깜박임, Tab으로 다음 입력창 가기, `InputFilter`,
  글자 꾸미기(`Spannable`), `setError`, `AutoCompleteTextView`, 높이가 정해진 여러 줄
  입력창 안에서 밀어 보기.

### 쓰레기 수집 (완료)
- 쓰이지 않는 객체를 지운다. 방식은 "표시하고 쓸어 내기"(`heap.rs`, `gc.rs`): 뿌리에서
  닿는 객체에 표시하고 나머지를 지운다. 객체는 자리를 옮기지 않아 번호(핸들)가 그대로이고,
  지운 자리는 새 객체가 다시 쓴다.
- 뿌리: 클래스의 static 필드와 `Class` 객체, 문자열 상수, 쌓인 화면(Activity)과 열어
  달라고 한 화면, 키보드 초점, 누르고 있는 터치, 스레드(멈춰 있는 실행의 지역 변수,
  `Thread` 객체, 쥐고 있거나 기다리는 `synchronized`), main의 할 일 줄, 마지막으로 잡힌 예외.
- "조용한 때"에만 한다: main이 아무 자바 코드도 실행하고 있지 않고 다른 스레드는 모두
  멈춰 있을 때 (`App::tick`의 첫머리, 터치·키를 전한 뒤). 런타임의 Rust 코드가 지역
  변수로 잠깐 쥔 객체는 찾을 수 없어서, 그런 코드가 도는 동안에는 하지 않는다. 그래서:
  - 런타임의 Rust 코드는 객체를 오래 쥘 때 반드시 뿌리에서 닿는 곳에 둔다. 객체를 쥐는
    필드를 새로 만들면 `Native::trace`(heap.rs)나 `Runtime::roots`(gc.rs),
    `Threads::trace`에 적는다. 이 함수들은 필드를 빠짐없이 적게 되어 있어(`..` 없음)
    `Native`·`ViewData`·`ActivityData`·`Frame`·`Thread`에 필드를 더하면 컴파일이 멈춘다.
  - main 스레드가 한 번에 오래 도는 동안(긴 onCreate, main이 join으로 기다리는 동안)에는
    수집하지 않는다. 그 일이 끝난 뒤에 한다.
  - 실행기(`exec::Task`)는 멈춰 있는 실행이 쥔 객체를 알려 주는 `trace`를 구현해야 한다.
- 때: 마지막 수집 뒤에 새로 만든 것이 그때 살아남은 것만큼(적어도 객체 5만 개 또는 8MB)
  쌓이면 한다. 살아 있는 것이 많을수록 드물게 한다.
- 끝난 스레드: 앱이 그 `Thread` 객체를 더 쥐고 있지 않으면 수집 때 자리를 비워 새
  스레드가 다시 쓴다 (한꺼번에 둘 수 있는 스레드는 1024개). 끝난 스레드의 `ThreadLocal`
  값도 그때 치운다.
- `MEARI_GC_STRESS`: 환경 변수를 주면 기회가 있을 때마다 수집한다. `1`이면 지운 자리를
  다시 쓰지 않아, 쓰이는 객체를 잘못 지웠을 때 그 객체를 읽는 자리에서 바로 멈춘다
  ("쓸어 낸 객체를 읽으려 했습니다"). `reuse`면 평소처럼 자리를 다시 쓴다. CI가 전체
  테스트를 두 가지로 한 번씩 더 돌린다.
- 확인 (`crates/meari-runtime/tests/gc.rs`): 자바 기본 부품 검사 64개를 런타임 하나에서
  사이사이 수집하며 세 바퀴 돌려도 결과가 진짜 자바와 같고 남는 객체 수가 같다. 스레드가
  객체 90만 개를 만들고 버리는 동안 수집이 스스로 돌고 스레드의 지역 변수만 쥔 객체는
  살아남는다. 스레드 3000개를 차례로 만들고 끝낸다. 움직임 앱을 10분 돌려도 객체 수가
  같고, 닫은 화면의 뷰들은 지워진다.
- Dodge: 30초쯤 하는 동안 객체 8천여 개가 쌓이던 것이 수집 뒤 천 개쯤으로 줄어든다.
  손으로 돌리는 시계에서 수집을 매번 돌린 실행과 한 번도 안 돌린 실행의 화면이 같다.
- 아직 없는 것: `finalize()`(부르지 않는다),
  닫지 않고 버린 파일 스트림 닫아 주기(열린 채 남는다),
  메모리 한도(`OutOfMemoryError`는 스레드 수에만 난다), 그림(Bitmap)의 점들을 크기에
  넣어 세기, 세대별·점진적 수집(수집 한 번이 살아 있는 객체 전부를 훑는다).

### 파일 읽고 쓰기 (완료)
- 앱은 안드로이드식 경로를 그대로 본다. 런타임이 `/data/data/<패키지>`(와
  `/data/user/0/<패키지>`)를 이 컴퓨터의 앱 폴더에 잇고(`Runtime::mount`), 파일을 다룰
  때마다 경로를 바꾼다 (`files.rs`). 경로의 `.`·`..`을 먼저 정리하므로 앱 폴더 밖으로
  나갈 수 없고, 이어지지 않은 경로(다른 앱의 폴더, 이 컴퓨터의 진짜 경로)는
  없는 파일로 보이며 쓸 수 없다. 윈도우에서 다른 뜻이 되는 이름(`:`, `\` 등이 든 것)도
  받지 않는다. 패키지 이름이 폴더 이름으로 위험하면 폴더를 잇지 않는다.
- 폴더는 앱이 처음 저장할 때 생긴다. 파일을 쓰지 않는 앱은 아무것도 남기지 않는다.
- 자바 쪽: `File`은 AOSP 원본에 Rust 구현을 끼웠고, `FileInputStream`·`FileOutputStream`·
  `FileDescriptor`는 자바로 직접 썼다. `FileReader`·`FileWriter`는 AOSP 것이다.
- 안드로이드 쪽: `Context`의 `getFilesDir`, `getCacheDir`, `getDir`, `openFileInput`,
  `openFileOutput`, `deleteFile`, `fileList`, `getPackageName`.
- 확인: 진짜 자바와 비교하는 파일 검사 4개(`testapps/corelib`), 폴더 밖으로 못 나가는지
  보는 테스트, `counter.apk`를 두 번 실행해 숫자가 이어지는지 보는 테스트
  (`crates/meari-player/tests/cli.rs`. 윈도우 CI에서는 진짜 창을 거친다). Wine에서
  `AppData\Local\Meari\dev.meari.counter\files\count.txt`가 생기는 것도 확인했다.
- 공유 저장소는 그 뒤에 이었다 (위 "자잘한 부품 한 묶음").
- 아직 없는 것: 남은 용량 묻기, `deleteOnExit`, 심볼릭 링크.

### 첫 진짜 앱: Dodge (됨)
- 목표: F-Droid의 오픈소스 게임 Dodge(`com.dozingcatsoftware.dodge`, GPL-3.0)를 고치지
  않고 실행한다. 공을 움직여 적을 피하는 게임으로, 자바로 화면을 직접 그린다.
  APK는 GPL이라 저장소에 넣지 않는다. 시험할 때만 f-droid.org에서 받아 쓴다.
- 고른 까닭: 후보 8개(F-Droid의 작은 앱, AndroidX·기계어 부품 없는 것)를 돌려 보니
  모두 리소스에서 막혔고, Dodge는 게임에 필요한 것(스레드, 직접 그리기)을 한 번에 넘게 한다.
- 순서:

| 단계 | 내용 | 상태 |
|---|---|---|
| 1 | 리소스 표 읽기: 앱 이름, 글자, 색, 숫자 (`Resources`, `Context.getString`) | 완료 |
| 2 | XML 화면 읽기(`setContentView(int)`, `findViewById`)와 Dodge가 쓰는 뷰들 | 완료 |
| 3 | 직접 그리기: `Canvas`, `Paint`, `Path`, `Bitmap`, `SurfaceView` | 완료 |
| 4 | 스레드와 `Handler`(게임이 스스로 움직이게) | 완료 |
| 5 | 터치·키보드 입력, 설정 저장(`SharedPreferences`), 나머지 자잘한 것 | 완료 |

- 2단계 뒤의 Dodge: 메뉴 화면이 폰에서와 같은 배치로 뜬다 (Wine에서 창으로 확인).
  "Free Play"를 누르면 메뉴가 사라지고 게임이 시작되지만 게임판은 아직 그려지지 않는다
  (SurfaceView가 자리만 차지한다). "Help/About"과 "Preferences"는 `android.content.Intent`가
  없어 멈춘다 (다른 화면으로 넘어가기).
- 3단계 뒤의 Dodge: 게임판을 그리는 코드는 돌 준비가 됐지만, Dodge는 게임 스레드가
  장면을 그리므로 화면에는 아직 검은 게임판만 보인다. 게임 스레드가 하는 일(한 박자
  진행 → 장면 그리기)을 시험용 코드로 대신 불러 보니 Dodge가 그린 게임판(출발·도착 구역,
  공, 총알들)이 그대로 나왔고, 디버그 빌드에서 장면당 2ms쯤 걸렸다.
- 4·5단계 뒤의 Dodge: 게임이 된다. 메뉴에서 "New Game"이나 "Free Play"를 누르면 총알들이
  스스로 움직이고, 마우스로 끌거나 방향키로 공을 옮겨 도착 구역에 닿으면 다음 판으로
  넘어간다. 목숨·판 숫자가 바뀌고, 최고 기록이 설정 저장소에 남아 다시 켜도 보인다.
  Esc(뒤로 가기)는 게임을 멈추고 메뉴를 보여 준다. "Help/About"은 두 번째 화면으로 열린다.
  Wine의 창에서 직접 눌러 확인했고, 릴리스 빌드로 CPU의 10~16%쯤을 쓴다.
  - "Preferences"는 그 뒤 설정 화면을 만들면서 열리게 됐다.
  - 안 되는 것: 기울여서 조종하기(센서 없음), 배경 사진 고르기. (메뉴 키의 옵션 메뉴는
    그 뒤에 됐다.)
- 스레드 (`threads.rs`, `exec/`):
  - 운영체제의 스레드를 쓰지 않는다. 자바 스레드 하나는 "멈췄다 이어 갈 수 있는 실행"
    (`exec::Task`: 해석기의 호출 기록 묶음)이고, 런타임이 한 번에 하나씩 차례를 준다.
    차례는 명령어 2만 개를 돌았거나, 잠들거나(sleep), 기다리게 되면(join, wait, 남이 쥔
    잠금) 넘어간다. 그래서 런타임 안쪽은 동시에 두 곳에서 건드려지지 않는다.
  - 메인 스레드는 멈추지 않는다: 창이 부른 일(그리기, 입력, 예약된 일)을 끝까지 하고
    돌아온다. 메인 스레드나, 런타임의 부품이 부른 자바 코드처럼 멈출 수 없는 자리에서
    기다려야 하면 그 자리에서 다른 스레드들을 돌린다. 아무도 깨워 줄 수 없으면 멈춰 있지
    않고 "서로를 기다리며…" 오류로 끝난다.
  - 다른 스레드들은 창이 `App::tick`(→ `Runtime::run_pending`)을 부를 때 돈다. 창은
    메시지를 처리하는 사이사이에 부르고, `App::next_tick_in`이 알려 주는 때까지 쉰다.
  - `synchronized`는 진짜 잠금이다 (같은 스레드는 겹쳐 쥘 수 있다). `Object.wait`·
    `notify`·`notifyAll`, `Thread`의 `start`·`join`·`sleep`·`yield`·`interrupt`·`isAlive`,
    스레드마다 따로인 `ThreadLocal`.
  - 스레드에서 아무도 받지 않은 예외가 나면 앱 전체가 그 오류로 멈춘다 (폰과 같다).
  - 손으로 돌리는 시계로 연 앱은 시각이 0(달력으로는 2020년 1월 1일)에서 시작해,
    실행할 때마다 앱이 보는 시각이 똑같다.
  - 시계는 런타임의 것 하나다 (`System.nanoTime`·`currentTimeMillis`, `SystemClock`,
    `Thread.sleep`, Handler의 예약이 모두 이것을 본다). 보통은 진짜 시계이고, 테스트와
    `--wait`는 손으로 돌리는 시계(`App::open_with_manual_clock`, `App::advance`)를 쓴다:
    진짜로 기다리지 않고, 같은 순서로 부르면 항상 같은 결과가 나온다.
  - `Handler`: 메인 스레드의 할 일 줄은 런타임에 있다 (`post`·`postDelayed`·`sendMessage*`·
    `removeCallbacks`·`removeMessages`, `View.post`, `Activity.runOnUiThread`). 다른
    스레드에서 맡겨도 메인 스레드의 차례에 돈다.
  - 아직 없는 것: 다른 스레드의 `Looper`(`Looper.prepare`·`loop`, `HandlerThread`),
    데몬 스레드·우선순위의 실제 효과, `Thread.getStackTrace`, 여러 CPU 쓰기(스레드가
    많아도 한 번에 하나만 돈다).
- 화면과 입력 (`android/screens.rs`):
  - 화면(Activity)은 쌓인다. `startActivity`·`startActivityForResult`(같은 앱의 클래스를
    이름으로 가리킨 것만)로 위에 쌓고, `finish`나 뒤로 가기로 닫으며, 결과는
    `onActivityResult`로 돌아온다. 맨 위 화면만 그려지고 입력을 받는다. 마지막 화면이
    닫히면 앱 창이 닫힌다. `Intent`는 덧붙인 값(extras)을 나른다.
  - 생명주기: onCreate → onStart → onResume, 가려질 때 onPause → onStop, 다시 보일 때
    onRestart → onStart → onResume, 닫힐 때 onDestroy. 창을 닫을 때도 차례로 부른다.
    창을 작게 접는 것(최소화)과 상태 저장·되살리기(`onSaveInstanceState`)는 잇지 않았다.
  - 터치: 마우스 왼쪽 단추가 손가락 하나다 (누름·끌기·뗌). 누른 자리의 가장 안쪽 뷰부터
    위로 올라가며 터치를 받는 뷰(`OnTouchListener`나 재정의한 `onTouchEvent`)를 찾고,
    끌기와 뗌은 그 뷰가 계속 받는다. 누를 수 있는 뷰(버튼)는 뗄 때 클릭이 된다.
  - 키보드: 윈도우 키를 안드로이드 키 번호로 바꿔(`input.rs`: 방향키, Enter, Esc=뒤로,
    글자·숫자 등) 키를 받을 뷰의 `onKeyDown`·`onKeyUp`으로, 받지 않으면 Activity로 보낸다.
    키를 받을 뷰는 앱이 `requestFocus`한 뷰, 없으면 화면에 보이는 첫 focusable 뷰다.
  - 글자가 뷰의 너비를 넘으면 낱말 사이에서 줄을 바꾼다.
  - 아직 없는 것: 다른 앱 열기(웹 주소 등. 알림만 남긴다), 여러 손가락,
    Tab·방향키로 초점 옮기기, 센서(없다고 대답한다).
- 확인: `testapps/motion`과 `crates/meari-runtime/tests/motion.rs`(손으로 돌리는 시계로
  공의 자리와 글자를 확인), 진짜 자바와 비교하는 스레드 검사 7개(`testapps/corelib`),
  스레드의 오류·서로 기다림이 멈춤이 아니라 오류가 되는지 보는 테스트, 윈도우 CI의
  `run --wait --keydown`(진짜 창이 키 메시지를 받는 길). 캡처는 `docs/screenshots/motion.png`.
- 직접 그리기:
  - 앱이 그리는 것은 창의 GDI가 아니라 런타임 안의 그림(`pixmap.rs`)에 점 단위로 그려진다
    (폰에서도 소프트웨어가 하는 일이다). 창은 완성된 그림을 `Canvas::draw_image`로 받아
    올리기만 한다. 그래서 윈도우 없이도 테스트가 점의 색을 확인할 수 있다.
  - 도형은 모두 다각형으로 바꿔 칠한다. 가장자리는 `Paint`의 antiAlias에 따라 매끄럽게
    하고, 겹친 곳은 감긴 방향(또는 홀짝)으로 판단한다. 테두리(STROKE)는 조각마다 네모,
    꺾이는 곳마다 동그라미를 만들어 한 번에 칠한다 (선 끝은 잘린 모양, 꺾이는 곳은 둥글게).
  - `Canvas`: drawRect·drawCircle·drawOval·drawRoundRect·drawLine(s)·drawPath·drawBitmap·
    drawText·drawColor, save/restore, translate·scale·rotate, clipRect(사각형만).
    `Path`: 선, 2·3차 굽은 선, 원·타원·사각형 더하기, 채우기 규칙 둘.
    `Bitmap`: 만들기, 크기 바꿔 베끼기, 점 읽고 쓰기. `Rect`·`RectF`·`Color`·`PorterDuff.Mode`.
  - 글자: 런타임에는 글꼴이 없어서, 그림 위에 놓을 글자를 목록으로 적어 두고 창이 그림
    위에 그린다. 그래서 글자는 항상 그 그림의 도형들 위에 나오고, 글자가 그려진 Bitmap을
    다른 곳에 그리면 글자는 따라가지 않는다(알림을 남긴다). `Paint.measureText`는 어림값이다.
  - `SurfaceView`: 뷰의 자리가 정해지면 그릴 곳(앞쪽·뒤쪽 그림)을 만들고 Callback의
    `surfaceCreated`·`surfaceChanged`를 부른다. `lockCanvas`는 뒤쪽 그림의 Canvas를
    내주고, `unlockCanvasAndPost`가 그 내용을 앞쪽으로 넘겨 화면에 보이게 한다. 바탕은 검정.
  - 앱의 뷰가 `onDraw`를 재정의했으면 그릴 때마다 투명한 그림을 주고 불러, 뷰의 바탕 위에
    올린다. `onSizeChanged`도 크기가 바뀔 때 부른다. `onMeasure` 재정의도 부른다 (위 "큰 수, 정규식,
    객체 저장, 격자 배치").
  - 아직 없는 것: JPEG 그림 읽기, 그림을 늘일 때 부드럽게 하기,
    `Matrix`·`Typeface`·`Shader`(그러데이션)·`PorterDuff` 나머지, `clipPath`, `drawArc`,
    `Path.arcTo`, 선 끝·꺾임 모양 고르기, `SurfaceHolder.setFixedSize`, `surfaceDestroyed`.
- 화면 XML과 배치:
  - 요소 하나가 뷰 하나다. 이름에 점이 없으면 `android.widget`·`android.view`의 뷰, 있으면
    앱의 클래스이고, 폰에서처럼 `(Context, AttributeSet)` 생성자로 만든다. 속성은 뷰의
    생성자 안에서 적용된다.
  - 아는 속성: `id`, `layout_width`·`height`·`weight`·`margin*`·`gravity`, `padding*`,
    `orientation`, `gravity`, `visibility`, `enabled`, `background`(색만), `text`,
    `textSize`, `textColor`, `lines`.
  - 배치는 안드로이드의 측정·배치 규칙을 줄여 옮긴 것이다: 부모가 자리의 조건을 주고
    자식이 크기를 정한다. LinearLayout(남는 자리를 weight로 나눔), FrameLayout(겹침),
    TableLayout·TableRow(줄끼리 칸 너비를 맞춘다: 칸은 그 칸에 든 것 가운데 가장 넓은 것만큼이고,
    `stretchColumns`의 칸들이 남는 자리를 똑같이 나눠 받고 `shrinkColumns`의 칸들이 모자란 만큼
    줄어든다. 여러 칸을 차지하는 것(`layout_span`)과 칸 번호 정하기(`layout_column`)는 없다).
  - 크기 단위는 화면 밀도를 보지 않는다: 1dp = 1sp = 1픽셀.
  - 테마: 매니페스트의 테마가 안드로이드의 밝은 테마를 물려받았는지만 본다. 어두우면
    창 바탕·글자·버튼 색이 바뀐다. 테마를 정하지 않은 앱은 밝은 바탕으로 둔다 (폰에서는
    안드로이드 버전에 따라 다르다). 테마에 적힌 스타일 항목들은 아직 쓰지 않는다 (화면
    XML의 `style` 속성은 쓴다).
  - 받아 주기만 하고 하는 일이 없는 것은 `Runtime::notice`로 이름을 적어 둔다 (모르는 XML
    속성, 키보드 초점, 없는 시스템 서비스). `meari run`은 표준 오류에 알리고, 앱 창은
    기록에 적는다.
  - `<include>`(다른 화면 파일을 그 자리에 넣기. 거기 적은 번호와 자리 속성이 넣은 뷰의 것을
    덮는다), `<merge>`(담는 뷰 없이 자식들만 내놓기), `<fragment>`(아래 "화면 조각").
- 자바로 쓴 안드로이드 부품 (`core/java/android`): `Bundle`, `Message`, `Handler`, `Looper`,
  `SystemClock`, `Intent`, `Uri`, `MotionEvent`, `KeyEvent`, `Window`, `SensorManager`, `SurfaceView`·`SurfaceHolder`, `android.graphics`의
  클래스들, `Display`·`WindowManager`·`DisplayMetrics`(화면 = 앱 창), `SharedPreferences`와
  `PreferenceManager`. 설정 저장소는 폰과 같은 자리(`shared_prefs/이름.xml`)에 같은 모양의
  XML로 적고, 읽을 때는 자기가 쓴 모양만 알아듣는다. `core.dex`를 만들 때 android.jar가
  필요해졌다 (Rust로 구현한 클래스의 모양을 컴파일 때 읽는다. 결과물에는 들어가지 않는다).
- 리소스에서 아직 없는 것: 언어·화면 밀도에 맞춰 고르기(지금은 조건 없는 기본값, 없으면
  밀도가 가장 높은 것. 그림 파일만 화면 밀도를 본다. 안드로이드 버전별로 따로 둔 파일은 그 뒤에
  고르게 됐다: "움직임을 실제로 보이게 하기"), 복수형의 언어별 규칙(하나와 그
  밖으로만 나눈다), 안드로이드 자체 리소스(`@android:...`, 번호가 `0x01`로 시작. 목록의
  줄 모양 몇 가지만 비슷하게 만들어 준다), 테마 속성(`?attr/...`).
- 확인: `testapps/label`(리소스 테스트 앱)과 `crates/meari-apk/tests/label_apk.rs`(깨진
  표에서 패닉하지 않는지 포함). F-Droid의 진짜 앱 8개의 리소스 표도 모두 읽힌다.

- 미뤄 둔 것: 짝 없는 서러게이트가 든 문자열의 정확한 표현.
- 런타임에서 미뤄 둔 것: 메서드 핸들 명령어 넷(`invoke-polymorphic`, `invoke-custom`,
  `const-method-handle`, `const-method-type`; 만나면 이름을 담은 오류로 멈춘다),
  예외의 `getStackTrace`(`printStackTrace`는 설명과 아는 만큼의 자리를 표준 오류에
  적는다), 리플렉션의 대부분(`Class.getMethod`·`forName`, `Method.invoke`, 필드 읽고 쓰기만 있다),
  런타임이 속을 따로 쥔 객체(뷰, 그림 등)의 `clone()`.
- 자바 기본 부품에서 아직 없는 것: `RandomAccessFile`, 파일 채널, `Locale`의 언어별 동작(이름만 담는다), `Charset` 객체,
  `java.text`의 나머지(`MessageFormat` 등), `java.nio`, `Character`의 유니코드
  분류 일부, 16진 실수 읽기, 서식의 `%g`·`%a`·날짜(`%t`). 글자 인코딩은 UTF-8, US-ASCII,
  ISO-8859-1(문자열 변환은 UTF-16도)만 안다. 없는 클래스·메서드를 부르면 자바 예외가
  아니라 이름을 담은 런타임 오류로 멈추고, 앱이 catch할 수 없다.
- 안드로이드 쪽에서 미뤄 둔 것: 기본 뷰(글자, 버튼)의 그리기는 Rust 쪽에 고정되어 있다.
- 창에서 미뤄 둔 것: 고해상도(DPI) 대응이 없어 배율이 높은 화면에서는 윈도우가
  확대해 보여 주므로 약간 흐리다.
- 해석기는 자바 메서드가 자바 메서드를 부를 때 Rust 스택을 쓰지 않는다 (호출 기록을
  목록에 쌓는다. 한도 4096). 런타임의 부품(네이티브 메서드)이 자바 메서드를 다시 부르는
  경우만 Rust 스택에 겹쳐 쌓이며, 이 깊이는 64로 제한한다. 한도를 넘으면 둘 다
  `StackOverflowError`가 된다. 윈도우 기본 스택(1MB)에서 디버그 빌드로도 넘치지 않는지
  `tests/interp.rs`가 확인하므로, 해석기의 `run` 함수를 키울 때는 이 검사를 본다.
- 검토 후보로만 기록: 윈도우 커널 드라이버로 안드로이드(리눅스)의 요청을 직접
  받는 방식(WSL 1이 리눅스용으로 쓴 방법). 기계어 부품(`.so`)을 다룰 때 다시 본다.
  드라이버 오류는 윈도우 전체를 멈추고 배포에 마이크로소프트 서명이 필요하므로
  지금은 하지 않는다.
