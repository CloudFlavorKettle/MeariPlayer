//! 소리: 자바로 쓴 소리 부품(`AudioTrack`, `SoundPool`, `MediaPlayer` 등)이 런타임의
//! 믹서([`crate::audio::Mixer`])에 묻는 창구.

use crate::audio;
use crate::native::{float, int, reference};
use crate::{ArrayData, Runtime, Value};

const HOST: &str = "Ldev/meari/android/Host;";

/// 배열의 `[offset, offset + count)` 범위. 범위가 배열 밖이면 들어가는 만큼만.
fn range(len: usize, offset: i32, count: i32) -> std::ops::Range<usize> {
    let start = (offset.max(0) as usize).min(len);
    let end = start.saturating_add(count.max(0) as usize).min(len);
    start..end
}

pub(crate) fn register(runtime: &mut Runtime) {
    runtime.register_intrinsic(HOST, "audioNew", "(IIZ)I", |runtime, args| {
        let (rate, channels, stream) = (int(args, 0), int(args, 1), int(args, 2) != 0);
        let id = runtime
            .audio
            .create(rate.max(0) as u32, channels.max(1) as usize, stream);
        Ok(Some(Value::Int(id)))
    });
    runtime.register_intrinsic(HOST, "audioShare", "(I)I", |runtime, args| {
        Ok(Some(Value::Int(runtime.audio.share(int(args, 0)))))
    });
    runtime.register_intrinsic(HOST, "audioWrite", "(I[SII)V", |runtime, args| {
        let Some(array) = reference(args, 1) else {
            return Ok(None);
        };
        let samples = match runtime.array(array) {
            Some(ArrayData::Short(data)) => {
                data[range(data.len(), int(args, 2), int(args, 3))].to_vec()
            }
            _ => return Ok(None),
        };
        runtime.audio.write(int(args, 0), &samples);
        Ok(None)
    });
    // 바이트로 된 점들: 8비트(부호 없음)거나 16비트(작은 쪽이 먼저).
    runtime.register_intrinsic(HOST, "audioWriteBytes", "(I[BIIZ)V", |runtime, args| {
        let Some(array) = reference(args, 1) else {
            return Ok(None);
        };
        let eight_bit = int(args, 4) != 0;
        let samples: Vec<i16> = match runtime.array(array) {
            Some(ArrayData::Byte(data)) => {
                let bytes = &data[range(data.len(), int(args, 2), int(args, 3))];
                match eight_bit {
                    true => bytes
                        .iter()
                        .map(|byte| (i16::from(*byte as u8) - 128) << 8)
                        .collect(),
                    false => bytes
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|pair| i16::from_le_bytes([pair[0] as u8, pair[1] as u8]))
                        .collect(),
                }
            }
            _ => return Ok(None),
        };
        runtime.audio.write(int(args, 0), &samples);
        Ok(None)
    });
    runtime.register_intrinsic(HOST, "audioPlay", "(I)V", |runtime, args| {
        runtime.audio.play(int(args, 0));
        // 창이 소리를 가져가기 시작하도록 깨운다.
        runtime.request_redraw();
        Ok(None)
    });
    runtime.register_intrinsic(HOST, "audioStop", "(IZ)V", |runtime, args| {
        runtime.audio.stop(int(args, 0), int(args, 1) != 0);
        Ok(None)
    });
    runtime.register_intrinsic(HOST, "audioRelease", "(I)V", |runtime, args| {
        runtime.audio.release(int(args, 0));
        Ok(None)
    });
    runtime.register_intrinsic(HOST, "audioVolume", "(IFF)V", |runtime, args| {
        runtime
            .audio
            .set_volume(int(args, 0), float(args, 1), float(args, 2));
        Ok(None)
    });
    runtime.register_intrinsic(HOST, "audioLoops", "(II)V", |runtime, args| {
        runtime.audio.set_loops(int(args, 0), int(args, 1));
        Ok(None)
    });
    runtime.register_intrinsic(HOST, "audioSpeed", "(IF)V", |runtime, args| {
        runtime.audio.set_speed(int(args, 0), float(args, 1));
        Ok(None)
    });
    runtime.register_intrinsic(HOST, "audioSeek", "(II)V", |runtime, args| {
        runtime.audio.seek(int(args, 0), i64::from(int(args, 1)));
        Ok(None)
    });
    runtime.register_intrinsic(HOST, "audioPlaying", "(I)Z", |runtime, args| {
        // 가져가는 창이 없으면 지금 시각까지 흘려보낸 뒤에 답한다.
        let now = runtime.now_nanos();
        runtime.audio.drain_by_clock(now);
        Ok(Some(Value::Int(
            runtime.audio.is_playing(int(args, 0)) as i32
        )))
    });
    runtime.register_intrinsic(HOST, "audioPending", "(I)I", |runtime, args| {
        let now = runtime.now_nanos();
        runtime.audio.drain_by_clock(now);
        let pending = runtime.audio.pending_frames(int(args, 0));
        Ok(Some(Value::Int(pending.min(i64::from(i32::MAX)) as i32)))
    });
    // 어느 것을 묻는가: 0 길이, 1 지금 자리, 2 지금까지 튼 양 (모두 틀 수), 3 빠르기.
    runtime.register_intrinsic(HOST, "audioInfo", "(II)I", |runtime, args| {
        let now = runtime.now_nanos();
        runtime.audio.drain_by_clock(now);
        let id = int(args, 0);
        let (length, position, played) = runtime.audio.progress(id);
        let value = match int(args, 1) {
            0 => length,
            1 => position,
            2 => played,
            _ => i64::from(runtime.audio.rate(id)),
        };
        Ok(Some(Value::Int(value.min(i64::from(i32::MAX)) as i32)))
    });
    // 소리 파일(WAV, Ogg)을 풀어 새 목소리에 담는다. 못 풀면 알림을 남기고 0.
    runtime.register_intrinsic(HOST, "audioDecode", "([B)I", |runtime, args| {
        let Some(array) = reference(args, 0) else {
            return Ok(Some(Value::Int(0)));
        };
        let bytes: Vec<u8> = match runtime.array(array) {
            Some(ArrayData::Byte(data)) => data.iter().map(|byte| *byte as u8).collect(),
            _ => return Ok(Some(Value::Int(0))),
        };
        let id = match audio::decode(&bytes) {
            Ok(decoded) => {
                let id = runtime.audio.create(decoded.rate, decoded.channels, false);
                runtime.audio.write(id, &decoded.samples);
                id
            }
            Err(why) => {
                runtime.notice(format!("소리 파일: {why}"));
                0
            }
        };
        Ok(Some(Value::Int(id)))
    });
    runtime.register_intrinsic(HOST, "audioMaster", "()F", |runtime, _| {
        Ok(Some(Value::Float(runtime.audio.master())))
    });
    runtime.register_intrinsic(HOST, "setAudioMaster", "(F)V", |runtime, args| {
        runtime.audio.set_master(float(args, 0));
        Ok(None)
    });
}
