//! 소리: 신호음, 효과음, 소리 파일, 스레드가 흘려보내는 소리, 벨소리, 소리 크기.
//! 스피커 없이, 런타임이 섞은 소리의 점들을 직접 가져가 본다.

use meari_runtime::audio::OUTPUT_RATE;
use meari_runtime::canvas::{DrawCommand, HeadlessCanvas};
use meari_runtime::{App, Touch};

const SOUND_APK: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/fixtures/sound.apk"
);
const WIDTH: i32 = 480;
const HEIGHT: i32 = 480;

fn open() -> App {
    let mut app = App::open_with_manual_clock(SOUND_APK, None).unwrap();
    render(&mut app);
    // 효과음이 준비됐다는 알림은 메인 스레드의 다음 차례에 온다.
    app.advance(1).unwrap();
    app
}

fn render(app: &mut App) -> HeadlessCanvas {
    let mut canvas = HeadlessCanvas::new();
    app.render(&mut canvas, WIDTH, HEIGHT).unwrap();
    canvas
}

fn texts(app: &mut App) -> Vec<(String, i32, i32)> {
    render(app)
        .commands
        .iter()
        .filter_map(|command| match command {
            DrawCommand::Text { text, x, y, .. } => Some((text.clone(), *x, *y)),
            _ => None,
        })
        .collect()
}

fn status(app: &mut App) -> String {
    texts(app)
        .first()
        .map(|(text, ..)| text.clone())
        .unwrap_or_default()
}

fn press(app: &mut App, wanted: &str) {
    let (_, x, y) = texts(app)
        .into_iter()
        .find(|(text, ..)| text == wanted)
        .unwrap_or_else(|| panic!("화면에 {wanted:?}가 없다"));
    app.touch(Touch::Down, x + 2, y + 2).unwrap();
    app.touch(Touch::Up, x + 2, y + 2).unwrap();
}

/// 창이 하듯이 소리를 가져간다: `millis` 동안의 점들 (왼쪽·오른쪽 번갈아).
fn listen(app: &mut App, millis: u64) -> Vec<i16> {
    let mut out = vec![0i16; (u64::from(OUTPUT_RATE) * millis / 1000) as usize * 2];
    app.mix_audio(&mut out);
    out
}

fn loudest(samples: &[i16]) -> i16 {
    samples
        .iter()
        .map(|value| value.saturating_abs())
        .max()
        .unwrap_or(0)
}

/// 왼쪽 채널이 0을 지나 올라가는 횟수: 소리의 높이(1초에 몇 번 떠는가)를 어림한다.
fn rising_crossings(samples: &[i16]) -> usize {
    let left: Vec<i16> = samples.iter().step_by(2).copied().collect();
    left.windows(2)
        .filter(|pair| pair[0] < 0 && pair[1] >= 0)
        .count()
}

/// 신호음: 0.2초 동안 400Hz가 나고 끝난다.
#[test]
fn a_tone_sounds_at_its_pitch_and_ends() {
    let mut app = open();
    app.set_audio_output(true);
    assert_eq!(status(&mut app), "효과음 준비됨");
    assert!(!app.audio_active());
    press(&mut app, "삑");
    assert!(app.audio_active());
    let heard = listen(&mut app, 100);
    assert!(loudest(&heard) > 5000);
    let crossings = rising_crossings(&heard);
    assert!(
        (38..=42).contains(&crossings),
        "0.1초에 40번쯤 떨어야 한다: {crossings}"
    );
    listen(&mut app, 150);
    assert!(!app.audio_active());
    assert_eq!(loudest(&listen(&mut app, 50)), 0);
}

/// 효과음(WAV): 겹쳐 틀면 더 크고, 0.25초 뒤에는 끝난다.
#[test]
fn sound_pool_effects_overlap() {
    let mut app = open();
    app.set_audio_output(true);
    press(&mut app, "효과음");
    assert_eq!(status(&mut app), "효과음 1");
    let one = loudest(&listen(&mut app, 20));
    assert!(one > 3000);
    listen(&mut app, 400);
    assert!(!app.audio_active());
    press(&mut app, "효과음");
    press(&mut app, "효과음");
    assert_eq!(status(&mut app), "효과음 3");
    let two = loudest(&listen(&mut app, 20));
    assert!(two > one + one / 2, "둘이 겹치면 더 크다: {one} → {two}");
}

/// 소리 파일(Ogg): 길이를 알고, 다 틀면 앱에 알린다.
#[test]
fn a_media_player_plays_an_ogg_file_to_the_end() {
    let mut app = open();
    press(&mut app, "가락");
    assert_eq!(status(&mut app), "가락 1.0초");
    // 가져가는 창이 없으면 시계에 맞춰 흘러간다.
    app.advance(500).unwrap();
    assert!(app.audio_active());
    assert_eq!(status(&mut app), "가락 1.0초");
    app.advance(700).unwrap();
    assert_eq!(status(&mut app), "가락 끝");
    let (frames, peak) = app.audio_heard();
    assert!(frames > u64::from(OUTPUT_RATE) * 9 / 10 && peak > 3000);
}

/// 스레드가 흘려보내는 소리: write는 버퍼가 찰 때마다 기다리므로 1초 분량을 쓰는 데
/// 1초쯤 걸리고, 소리는 끊기지 않고 난다.
#[test]
fn an_audio_track_stream_is_paced_by_playback() {
    let mut app = open();
    press(&mut app, "흐름");
    app.advance(500).unwrap();
    assert_eq!(status(&mut app), "흐름 시작");
    app.advance(700).unwrap();
    assert_eq!(status(&mut app), "흐름 끝 16000");
    assert!(!app.audio_active());
    let (frames, peak) = app.audio_heard();
    assert!(
        frames > u64::from(OUTPUT_RATE) * 9 / 10,
        "1초쯤 소리가 났어야 한다: {frames}"
    );
    assert!((8000..=9100).contains(&peak));
}

/// 벨소리는 메아리가 만든 종소리이고, 소리 크기를 줄이면 작게 난다.
#[test]
fn the_bell_rings_and_volume_scales_it() {
    let mut app = open();
    app.set_audio_output(true);
    press(&mut app, "종");
    assert_eq!(status(&mut app), "종 울림");
    let full = loudest(&listen(&mut app, 100));
    assert!(full > 5000);
    listen(&mut app, 2000);
    assert!(!app.audio_active());
    for _ in 0..8 {
        press(&mut app, "작게");
    }
    assert_eq!(status(&mut app), "크기 7/15");
    press(&mut app, "종");
    let quiet = loudest(&listen(&mut app, 100));
    assert!(quiet * 2 < full + 400 && quiet > 1000, "{full} → {quiet}");
    press(&mut app, "크게");
    assert_eq!(status(&mut app), "크기 8/15");
}

/// 소리가 나는 중에 쓰레기 수집이 돌아도 이어지고, 앱을 닫으면 목소리들이 놓인다.
#[test]
fn sound_survives_garbage_collection_and_closing() {
    let mut app = open();
    press(&mut app, "가락");
    press(&mut app, "흐름");
    app.advance(300).unwrap();
    app.collect_garbage();
    app.advance(1000).unwrap();
    // 둘 다 끝났다 (끝났다는 알림은 늦게 온 쪽이 화면에 남는다).
    assert!(["흐름 끝 16000", "가락 끝"].contains(&status(&mut app).as_str()));
    assert!(!app.audio_active());
    app.close().unwrap();
}
