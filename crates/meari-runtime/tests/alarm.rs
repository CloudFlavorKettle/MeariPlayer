//! 알림(`Notification`·`NotificationManager`), 알람(`AlarmManager`·`PendingIntent`),
//! 서비스(`Service`), 방송 받기(`BroadcastReceiver`)를 검증한다
//! (`tests/fixtures/alarm.apk`, 소스는 `testapps/alarm`).

use meari_runtime::canvas::{DrawCommand, HeadlessCanvas};
use meari_runtime::{App, AppNotification, NotificationEvent};

const ALARM_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/alarm.apk"
);

fn open() -> App {
    App::open_with_manual_clock(ALARM_APK, None).unwrap()
}

/// 화면의 글자들과 그 자리. 맡겨 둔 일이 돌도록 먼저 차례를 준다.
fn texts(app: &mut App) -> Vec<(String, i32, i32)> {
    app.tick().unwrap();
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, 360, 640).unwrap();
    canvas
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::Text { text, x, y, .. } => Some((text.clone(), *x, *y)),
            _ => None,
        })
        .collect()
}

/// "기록:" 줄 (너비를 넘어 접힌 줄들을 빈칸으로 잇는다).
fn log(app: &mut App) -> String {
    let texts = texts(app);
    let first_button = texts
        .iter()
        .find(|(text, _, _)| text == "알림")
        .map_or(i32::MAX, |(_, _, y)| *y);
    texts
        .iter()
        .filter(|(_, _, y)| *y < first_button - 10)
        .map(|(text, _, _)| text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

fn click(app: &mut App, label: &str) {
    let texts = texts(app);
    let (_, x, y) = texts
        .iter()
        .find(|(text, _, _)| text == label)
        .unwrap_or_else(|| panic!("{label}이(가) 없습니다: {texts:?}"));
    app.click(x + 2, y + 2).unwrap();
}

fn posted(key: &str, title: &str, text: &str, ongoing: bool) -> NotificationEvent {
    NotificationEvent::Posted(AppNotification {
        key: key.into(),
        title: title.into(),
        text: text.into(),
        ongoing,
    })
}

#[test]
fn notification_is_posted_and_click_opens_the_screen() {
    let mut app = open();
    assert!(log(&mut app).ends_with("준비truefalsetrue"));
    click(&mut app, "알림");
    assert!(log(&mut app).ends_with("알림true"));
    assert_eq!(
        app.take_notification_events(),
        [posted("|7", "메아리 알람", "눌러서 열기", false)]
    );
    assert_eq!(app.notifications().len(), 1);
    // 같은 내용으로 다시 띄우면 다시 알리지 않는다.
    click(&mut app, "알림");
    assert_eq!(app.take_notification_events(), []);
    // 누르면 적어 둔 화면이 열리고, 스스로 거둬지는 알림(autoCancel)이라 사라진다.
    app.notification_clicked("|7").unwrap();
    let all: Vec<String> = texts(&mut app)
        .into_iter()
        .map(|(text, _, _)| text)
        .collect();
    assert_eq!(all, ["자세히: 알림에서 옴"]);
    assert_eq!(
        app.take_notification_events(),
        [NotificationEvent::Cancelled("|7".into())]
    );
    assert!(app.notifications().is_empty());
    // 없는 알림을 눌렀다고 해도 아무 일도 없다.
    app.notification_clicked("|7").unwrap();
    app.notification_clicked("없는 것").unwrap();
}

#[test]
fn cancel_all_removes_notifications() {
    let mut app = open();
    click(&mut app, "알림");
    click(&mut app, "거두기");
    assert_eq!(
        app.take_notification_events(),
        [
            posted("|7", "메아리 알람", "눌러서 열기", false),
            NotificationEvent::Cancelled("|7".into())
        ]
    );
    click(&mut app, "거두기");
    assert_eq!(app.take_notification_events(), []);
}

#[test]
fn alarm_rings_once_at_its_time_and_can_be_cancelled() {
    let mut app = open();
    click(&mut app, "알람 3초");
    assert!(log(&mut app).ends_with("맡김true"));
    app.advance(2900).unwrap();
    assert!(log(&mut app).ends_with("맡김true"));
    app.advance(200).unwrap();
    assert!(log(&mut app).ends_with("울림1"));
    app.advance(10_000).unwrap();
    assert!(log(&mut app).ends_with("울림1"));
    // 다시 맡겼다가 취소하면 울리지 않는다.
    click(&mut app, "알람 3초");
    click(&mut app, "알람 취소");
    app.advance(10_000).unwrap();
    assert!(log(&mut app).ends_with("취소"));
    let notices = app.take_notices();
    assert!(
        notices.iter().any(|notice| notice.contains("AlarmManager")),
        "{notices:?}"
    );
}

#[test]
fn repeating_alarm_keeps_ringing_until_cancelled() {
    let mut app = open();
    click(&mut app, "되풀이");
    app.advance(1000).unwrap();
    let first = log(&mut app);
    app.advance(2000).unwrap();
    let second = log(&mut app);
    app.advance(2000).unwrap();
    let third = log(&mut app);
    assert!(
        first.ends_with("울림1") || first.ends_with("울림2"),
        "{first}"
    );
    assert_ne!(first, second);
    assert_ne!(second, third);
    click(&mut app, "알람 취소");
    app.advance(10_000).unwrap();
    app.collect_garbage();
    assert!(log(&mut app).ends_with("취소"));
}

#[test]
fn service_runs_broadcasts_and_stops_itself() {
    let mut app = open();
    click(&mut app, "서비스 시작");
    // 시작은 부른 쪽이 돌아간 뒤에 일어난다: "시작"이 먼저 적힌다.
    let now = log(&mut app);
    assert!(now.ends_with("시작:.TickService 만듦1 명령1:3"), "{now}");
    assert_eq!(
        app.take_notification_events(),
        [posted("|3", "세는 중", "0번 보냄", true)]
    );
    app.advance(1000).unwrap();
    assert!(log(&mut app).ends_with("받음1"));
    app.collect_garbage();
    app.advance(1000).unwrap();
    assert!(log(&mut app).ends_with("받음2"));
    app.advance(1000).unwrap();
    // 세 번을 채우면 스스로 끝나고, 띄워 둔 알림도 거둔다.
    let now = log(&mut app);
    assert!(now.ends_with("받음3 없앰"), "{now}");
    let events = app.take_notification_events();
    assert_eq!(events.len(), 4, "{events:?}");
    assert_eq!(events[2], posted("|3", "세는 중", "3번 보냄", true));
    assert_eq!(events[3], NotificationEvent::Cancelled("|3".into()));
    app.advance(5000).unwrap();
    assert!(log(&mut app).ends_with("받음3 없앰"));
    // 다시 시작하면 새로 만들어진다. 멈추라고 하면 끝난다.
    click(&mut app, "서비스 시작");
    assert!(log(&mut app).ends_with("만듦2 명령2:3"));
    click(&mut app, "서비스 멈춤");
    let now = log(&mut app);
    assert!(now.ends_with("멈춤true 없앰"), "{now}");
    app.advance(5000).unwrap();
    assert!(log(&mut app).ends_with("멈춤true 없앰"));
    assert!(app.notifications().is_empty());
}

#[test]
fn bound_service_lives_while_bound() {
    let mut app = open();
    click(&mut app, "잇기");
    let now = log(&mut app);
    assert!(
        now.ends_with("잇기true 만듦1 묶임 이어짐:.TickService1"),
        "{now}"
    );
    // 이어져 있는 동안에는 멈추라고 해도 남는다.
    click(&mut app, "서비스 멈춤");
    assert!(log(&mut app).ends_with("멈춤false"));
    click(&mut app, "잇기");
    let now = log(&mut app);
    assert!(now.ends_with("풀기 풀림 없앰"), "{now}");
}

#[test]
fn closing_the_app_ends_services_and_receivers() {
    let mut app = open();
    click(&mut app, "서비스 시작");
    app.advance(1000).unwrap();
    assert!(log(&mut app).ends_with("받음1"));
    app.close().unwrap();
    // 서비스가 띄운 알림이 거둬졌다.
    assert!(app.notifications().is_empty());
}
