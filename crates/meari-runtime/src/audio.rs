//! 소리: 앱이 내는 소리들을 하나로 섞는다.
//!
//! 앱은 소리를 "목소리"(Voice) 단위로 다룬다: 점(샘플)들을 담고, 틀고, 멈춘다. `AudioTrack`,
//! `SoundPool`, `MediaPlayer`, 벨소리가 모두 목소리 위에 자바로 쓰여 있다. 섞은 결과는
//! 항상 44.1kHz·스테레오·16비트이고, 창(플레이어)이 [`Mixer::mix`]로 가져가 스피커에 보낸다.
//! 가져갈 곳이 없으면(테스트, 소리 장치가 없는 컴퓨터) 런타임의 시계에 맞춰 스스로
//! 흘려보낸다: 소리는 나지 않지만 길이만큼 시간이 지나면 끝난다.

use std::collections::VecDeque;
use std::sync::Arc;

/// 섞은 소리의 빠르기: 1초에 44100 틀(frame). 틀 하나는 왼쪽·오른쪽 점 한 쌍이다.
pub const OUTPUT_RATE: u32 = 44_100;
/// 한꺼번에 둘 수 있는 목소리 수. 앱이 놓아주지(release) 않고 계속 만들 때의 한도다.
const MAX_VOICES: usize = 512;
/// 파일 하나를 풀었을 때 받아들이는 가장 긴 소리 (점의 수). 44.1kHz 스테레오로 10분쯤.
const MAX_DECODED_SAMPLES: usize = 64 * 1024 * 1024;

/// 목소리가 담은 점들.
enum Data {
    /// 한 번 담아 두고 되풀이해 트는 것 (효과음, 음악 파일). 여러 목소리가 함께 쓴다.
    Fixed(Arc<Vec<i16>>),
    /// 앱이 계속 이어 붙이는 것 (`AudioTrack`의 흘려보내기 방식). 튼 만큼 앞에서 버린다.
    Stream(VecDeque<i16>),
}

struct Voice {
    data: Data,
    /// 담긴 소리의 빠르기(1초의 틀 수)와 채널 수(1이나 2).
    rate: u32,
    channels: usize,
    playing: bool,
    /// 지금 틀고 있는 자리 (틀 단위. 소수 부분은 두 틀 사이).
    position: f64,
    /// 지금까지 튼 틀 수 (되풀이와 이어 붙인 것을 모두 더해서).
    played: u64,
    /// 끝까지 간 뒤 더 되풀이할 횟수. 음수면 끝없이.
    loops: i32,
    /// 왼쪽·오른쪽 크기 (0~1)와 빠르기 배율.
    volume: (f32, f32),
    speed: f32,
    /// 끝까지 틀고 나면 스스로 사라진다 (한 번 울리고 마는 효과음).
    one_shot: bool,
}

impl Voice {
    fn frames(&self) -> usize {
        let samples = match &self.data {
            Data::Fixed(samples) => samples.len(),
            Data::Stream(samples) => samples.len(),
        };
        samples / self.channels
    }

    /// `frame`번째 틀의 왼쪽·오른쪽 값. 밖이면 0.
    fn frame(&self, frame: usize) -> (f32, f32) {
        let at = frame * self.channels;
        let sample = |index: usize| -> f32 {
            match &self.data {
                Data::Fixed(samples) => samples.get(index).copied().unwrap_or(0) as f32,
                Data::Stream(samples) => samples.get(index).copied().unwrap_or(0) as f32,
            }
        };
        match self.channels {
            1 => (sample(at), sample(at)),
            _ => (sample(at), sample(at + 1)),
        }
    }

    /// 틀 소리가 남았는가.
    fn audible(&self) -> bool {
        self.playing && (self.position as usize) < self.frames()
    }
}

/// 앱의 소리들을 섞는 곳.
pub struct Mixer {
    voices: Vec<Option<Voice>>,
    /// 전체 크기 (0~1). `AudioManager.setStreamVolume`이 바꾼다.
    master: f32,
    /// 창이 소리를 가져가는가. 아니면 시계에 맞춰 스스로 흘려보낸다.
    pulled: bool,
    /// 스스로 흘려보낼 때: 어느 시각까지 흘려보냈는가 (런타임 시계, 나노초).
    drained_until: i128,
    /// 지금까지 섞어 내보낸 틀 가운데 소리가 있던 것의 수와, 가장 컸던 값. 테스트가 본다.
    heard_frames: u64,
    peak: i16,
}

impl Default for Mixer {
    fn default() -> Self {
        Mixer {
            voices: Vec::new(),
            master: 1.0,
            pulled: false,
            drained_until: 0,
            heard_frames: 0,
            peak: 0,
        }
    }
}

impl Mixer {
    /// 새 목소리를 만든다. 번호(1부터)를 돌려준다. 더 만들 수 없으면 0.
    pub fn create(&mut self, rate: u32, channels: usize, stream: bool) -> i32 {
        let voice = Voice {
            data: match stream {
                true => Data::Stream(VecDeque::new()),
                false => Data::Fixed(Arc::new(Vec::new())),
            },
            rate: rate.clamp(1_000, 192_000),
            channels: channels.clamp(1, 2),
            playing: false,
            position: 0.0,
            played: 0,
            loops: 0,
            volume: (1.0, 1.0),
            speed: 1.0,
            one_shot: false,
        };
        match self.voices.iter().position(Option::is_none) {
            Some(free) => {
                self.voices[free] = Some(voice);
                free as i32 + 1
            }
            None if self.voices.len() < MAX_VOICES => {
                self.voices.push(Some(voice));
                self.voices.len() as i32
            }
            None => 0,
        }
    }

    fn voice(&mut self, id: i32) -> Option<&mut Voice> {
        let index = usize::try_from(id).ok()?.checked_sub(1)?;
        self.voices.get_mut(index)?.as_mut()
    }

    /// 같은 소리를 함께 쓰는 새 목소리 (효과음 하나를 겹쳐 틀 때). 흘려보내는 목소리는 안 된다.
    pub fn share(&mut self, id: i32) -> i32 {
        let Some(voice) = self.voice(id) else {
            return 0;
        };
        let Data::Fixed(samples) = &voice.data else {
            return 0;
        };
        let (samples, rate, channels) = (samples.clone(), voice.rate, voice.channels);
        let made = self.create(rate, channels, false);
        if let Some(voice) = self.voice(made) {
            voice.data = Data::Fixed(samples);
        }
        made
    }

    /// 점들을 담는다. 흘려보내는 목소리는 뒤에 이어 붙이고, 아니면 통째로 바꾼다.
    pub fn write(&mut self, id: i32, samples: &[i16]) {
        if let Some(voice) = self.voice(id) {
            match &mut voice.data {
                Data::Stream(queue) => queue.extend(samples),
                Data::Fixed(fixed) => {
                    *fixed = Arc::new(samples.to_vec());
                    voice.position = 0.0;
                }
            }
        }
    }

    pub fn play(&mut self, id: i32) {
        if let Some(voice) = self.voice(id) {
            voice.playing = true;
        }
    }

    /// 멈춘다. `rewind`면 처음으로 되감는다 (흘려보내는 목소리는 남은 것을 버린다).
    pub fn stop(&mut self, id: i32, rewind: bool) {
        if let Some(voice) = self.voice(id) {
            voice.playing = false;
            if rewind {
                voice.position = 0.0;
                if let Data::Stream(queue) = &mut voice.data {
                    queue.clear();
                }
            }
        }
    }

    pub fn release(&mut self, id: i32) {
        if let Some(slot) = usize::try_from(id)
            .ok()
            .and_then(|id| id.checked_sub(1))
            .and_then(|index| self.voices.get_mut(index))
        {
            *slot = None;
        }
    }

    pub fn set_volume(&mut self, id: i32, left: f32, right: f32) {
        if let Some(voice) = self.voice(id) {
            voice.volume = (left.clamp(0.0, 1.0), right.clamp(0.0, 1.0));
        }
    }

    pub fn set_loops(&mut self, id: i32, loops: i32) {
        if let Some(voice) = self.voice(id) {
            voice.loops = loops;
        }
    }

    pub fn set_speed(&mut self, id: i32, speed: f32) {
        if let Some(voice) = self.voice(id) {
            voice.speed = if speed.is_finite() {
                speed.clamp(0.1, 8.0)
            } else {
                1.0
            };
        }
    }

    pub fn set_one_shot(&mut self, id: i32) {
        if let Some(voice) = self.voice(id) {
            voice.one_shot = true;
        }
    }

    /// 트는 자리를 옮긴다 (틀 단위).
    pub fn seek(&mut self, id: i32, frame: i64) {
        if let Some(voice) = self.voice(id) {
            if matches!(voice.data, Data::Fixed(_)) {
                voice.position = frame.clamp(0, voice.frames() as i64) as f64;
            }
        }
    }

    /// 틀고 있고 틀 소리가 남았는가.
    pub fn is_playing(&mut self, id: i32) -> bool {
        self.voice(id).is_some_and(|voice| voice.audible())
    }

    /// 아직 틀지 않고 남은 틀 수.
    pub fn pending_frames(&mut self, id: i32) -> i64 {
        self.voice(id)
            .map(|voice| voice.frames() as i64 - voice.position as i64)
            .unwrap_or(0)
            .max(0)
    }

    /// 담긴 소리의 길이 (틀 수)와 지금 자리, 지금까지 튼 틀 수.
    pub fn progress(&mut self, id: i32) -> (i64, i64, i64) {
        self.voice(id)
            .map(|voice| {
                (
                    voice.frames() as i64,
                    voice.position as i64,
                    voice.played as i64,
                )
            })
            .unwrap_or((0, 0, 0))
    }

    pub fn rate(&mut self, id: i32) -> u32 {
        self.voice(id)
            .map(|voice| voice.rate)
            .unwrap_or(OUTPUT_RATE)
    }

    pub fn set_master(&mut self, volume: f32) {
        self.master = volume.clamp(0.0, 1.0);
    }

    pub fn master(&self) -> f32 {
        self.master
    }

    /// 틀 소리가 하나라도 남았는가. 창은 이것이 참인 동안 소리를 가져간다.
    pub fn active(&self) -> bool {
        self.voices.iter().flatten().any(Voice::audible)
    }

    /// 창이 소리를 가져가기로 했다: 이제 시계에 맞춰 스스로 흘려보내지 않는다.
    pub fn set_pulled(&mut self, pulled: bool) {
        self.pulled = pulled;
    }

    /// 지금까지 소리가 난 틀 수와 가장 컸던 값.
    pub fn heard(&self) -> (u64, i16) {
        (self.heard_frames, self.peak)
    }

    /// 다음 소리를 `out`(왼쪽·오른쪽이 번갈아 든 점들)에 섞어 넣는다. 그만큼 목소리들이
    /// 앞으로 간다. 소리가 조금이라도 들었으면 `true`.
    pub fn mix(&mut self, out: &mut [i16]) -> bool {
        out.fill(0);
        let frames = out.len() / 2;
        let mut sum = vec![0.0f32; frames * 2];
        let mut any = false;
        for slot in &mut self.voices {
            let Some(voice) = slot else {
                continue;
            };
            if !voice.playing {
                continue;
            }
            let step = f64::from(voice.rate) * f64::from(voice.speed) / f64::from(OUTPUT_RATE);
            let mut finished = false;
            for frame in 0..frames {
                let mut total = voice.frames();
                if voice.position as usize >= total {
                    match &voice.data {
                        // 이어 붙일 것을 기다린다.
                        Data::Stream(_) => break,
                        Data::Fixed(_) if voice.loops != 0 && total > 0 => {
                            if voice.loops > 0 {
                                voice.loops -= 1;
                            }
                            voice.position -= total as f64;
                        }
                        Data::Fixed(_) => {
                            finished = true;
                            break;
                        }
                    }
                    total = voice.frames();
                    if voice.position as usize >= total {
                        voice.position = 0.0;
                    }
                }
                // 두 틀 사이는 곧은 선으로 잇는다.
                let whole = voice.position as usize;
                let part = (voice.position - whole as f64) as f32;
                let (left, right) = voice.frame(whole);
                let (next_left, next_right) = match whole + 1 < total {
                    true => voice.frame(whole + 1),
                    false => (left, right),
                };
                sum[frame * 2] += (left + (next_left - left) * part) * voice.volume.0;
                sum[frame * 2 + 1] += (right + (next_right - right) * part) * voice.volume.1;
                let before = voice.position as u64;
                voice.position += step;
                voice.played += voice.position as u64 - before;
                any = true;
            }
            // 흘려보내는 목소리는 튼 만큼 앞에서 버린다.
            if let Data::Stream(queue) = &mut voice.data {
                let done = (voice.position as usize).min(queue.len() / voice.channels);
                queue.drain(..done * voice.channels);
                voice.position -= done as f64;
            }
            if finished {
                voice.playing = false;
                voice.position = 0.0;
                if voice.one_shot {
                    *slot = None;
                }
            }
        }
        if !any {
            return false;
        }
        for (slot, value) in out.iter_mut().zip(&sum) {
            *slot = (value * self.master).clamp(-32768.0, 32767.0) as i16;
        }
        let loudest = out
            .iter()
            .map(|value| value.saturating_abs())
            .max()
            .unwrap_or(0);
        if loudest > 0 {
            self.heard_frames += frames as u64;
            self.peak = self.peak.max(loudest);
        }
        true
    }

    /// 가져가는 창이 없을 때: 시각 `now`(나노초)까지의 소리를 섞어서 버린다.
    pub fn drain_by_clock(&mut self, now: i128) {
        if self.pulled || now <= self.drained_until {
            return;
        }
        if !self.active() {
            self.drained_until = now;
            return;
        }
        let nanos_per_frame = 1_000_000_000i128 / i128::from(OUTPUT_RATE) + 1;
        let mut frames = ((now - self.drained_until) / nanos_per_frame) as usize;
        self.drained_until += frames as i128 * nanos_per_frame;
        let mut scratch = [0i16; 4096];
        while frames > 0 && self.active() {
            let count = frames.min(scratch.len() / 2);
            self.mix(&mut scratch[..count * 2]);
            frames -= count;
        }
        if frames > 0 {
            self.drained_until = now;
        }
    }
}

/// 풀어 낸 소리 파일: 점들, 빠르기, 채널 수.
pub struct Decoded {
    pub samples: Vec<i16>,
    pub rate: u32,
    pub channels: usize,
}

/// 소리 파일(WAV, Ogg Vorbis)을 푼다. 모르는 형식이나 깨진 파일은 까닭을 담은 오류.
pub fn decode(data: &[u8]) -> Result<Decoded, String> {
    if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WAVE") {
        decode_wav(data)
    } else if data.starts_with(b"OggS") {
        decode_ogg(data)
    } else if data.starts_with(b"ID3") || data.first() == Some(&0xFF) {
        Err("MP3 소리 파일은 아직 읽지 못합니다".into())
    } else {
        Err("알 수 없는 소리 파일 형식입니다".into())
    }
}

fn decode_wav(data: &[u8]) -> Result<Decoded, String> {
    let u16_at = |at: usize| -> Option<u16> {
        Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
    };
    let u32_at = |at: usize| -> Option<u32> {
        Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
    };
    let broken = || "깨진 WAV 파일입니다".to_string();
    let mut at = 12;
    let mut format = None;
    loop {
        let name = data.get(at..at + 4).ok_or_else(broken)?;
        let size = u32_at(at + 4).ok_or_else(broken)? as usize;
        let body = at + 8;
        match name {
            b"fmt " => {
                let kind = u16_at(body).ok_or_else(broken)?;
                let channels = u16_at(body + 2).ok_or_else(broken)? as usize;
                let rate = u32_at(body + 4).ok_or_else(broken)?;
                let bits = u16_at(body + 14).ok_or_else(broken)?;
                format = Some((kind, channels, rate, bits));
            }
            b"data" => {
                let (kind, channels, rate, bits) = format.ok_or_else(broken)?;
                if !(1..=2).contains(&channels) || rate == 0 {
                    return Err("이 WAV 파일의 채널 수나 빠르기는 지원하지 않습니다".into());
                }
                let end = body.saturating_add(size).min(data.len());
                let bytes = data.get(body..end).ok_or_else(broken)?;
                let samples: Vec<i16> = match (kind, bits) {
                    (1, 8) => bytes
                        .iter()
                        .map(|byte| (i16::from(*byte) - 128) << 8)
                        .collect(),
                    (1, 16) => bytes
                        .as_chunks::<2>()
                        .0
                        .iter()
                        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
                        .collect(),
                    (1, 24) => bytes
                        .as_chunks::<3>()
                        .0
                        .iter()
                        .map(|three| i16::from_le_bytes([three[1], three[2]]))
                        .collect(),
                    (3, 32) => bytes
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .map(|four| {
                            let value = f32::from_le_bytes([four[0], four[1], four[2], four[3]]);
                            (value.clamp(-1.0, 1.0) * 32767.0) as i16
                        })
                        .collect(),
                    _ => return Err("이 WAV 파일의 점 형식은 지원하지 않습니다".into()),
                };
                if samples.len() > MAX_DECODED_SAMPLES {
                    return Err("소리 파일이 너무 깁니다".into());
                }
                return Ok(Decoded {
                    samples,
                    rate,
                    channels,
                });
            }
            _ => {}
        }
        // 덩어리는 짝수 길이로 맞춰져 있다.
        at = body.checked_add(size + (size & 1)).ok_or_else(broken)?;
    }
}

fn decode_ogg(data: &[u8]) -> Result<Decoded, String> {
    let broken = |error: lewton::VorbisError| format!("Ogg 소리 파일을 읽지 못했습니다: {error}");
    let mut reader =
        lewton::inside_ogg::OggStreamReader::new(std::io::Cursor::new(data)).map_err(broken)?;
    let rate = reader.ident_hdr.audio_sample_rate;
    let source_channels = usize::from(reader.ident_hdr.audio_channels);
    if source_channels == 0 || rate == 0 {
        return Err("깨진 Ogg 소리 파일입니다".into());
    }
    let channels = source_channels.min(2);
    let mut samples = Vec::new();
    while let Some(packet) = reader.read_dec_packet_itl().map_err(broken)? {
        match source_channels {
            1 | 2 => samples.extend_from_slice(&packet),
            // 채널이 더 많으면 앞의 둘만 쓴다.
            _ => {
                for frame in packet.chunks_exact(source_channels) {
                    samples.extend_from_slice(&frame[..2]);
                }
            }
        }
        if samples.len() > MAX_DECODED_SAMPLES {
            return Err("소리 파일이 너무 깁니다".into());
        }
    }
    Ok(Decoded {
        samples,
        rate,
        channels,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(frames: usize) -> Vec<i16> {
        (0..frames)
            .map(|frame| if frame % 2 == 0 { 8000 } else { -8000 })
            .collect()
    }

    /// 한 번 담은 소리는 길이만큼 나고 끝난다. 빠르기가 다르면 길이가 그만큼 달라진다.
    #[test]
    fn a_fixed_voice_plays_once_and_stops() {
        let mut mixer = Mixer::default();
        let id = mixer.create(22_050, 1, false);
        mixer.write(id, &tone(1000));
        assert!(!mixer.active());
        mixer.play(id);
        assert!(mixer.is_playing(id));
        let mut out = vec![0i16; 2 * 1500];
        assert!(mixer.mix(&mut out));
        assert_eq!(out[0], 8000);
        assert_eq!(out[1], 8000);
        assert!(mixer.is_playing(id), "22kHz 1000틀은 44kHz 2000틀이다");
        mixer.mix(&mut out);
        assert!(!mixer.is_playing(id));
        assert!(!mixer.mix(&mut out), "끝난 뒤에는 소리가 없다");
        assert!(out.iter().all(|value| *value == 0));
    }

    /// 되풀이 횟수, 크기, 한 번 울리고 사라지는 목소리.
    #[test]
    fn loops_volume_and_one_shots() {
        let mut mixer = Mixer::default();
        let id = mixer.create(OUTPUT_RATE, 2, false);
        mixer.write(id, &[1000, -1000, 1000, -1000]);
        mixer.set_loops(id, 1);
        mixer.set_volume(id, 0.5, 1.0);
        mixer.set_one_shot(id);
        mixer.play(id);
        let mut out = vec![0i16; 2 * 8];
        mixer.mix(&mut out);
        assert_eq!(
            &out[..10],
            &[500, -1000, 500, -1000, 500, -1000, 500, -1000, 0, 0]
        );
        assert_eq!(
            mixer.progress(id),
            (0, 0, 0),
            "한 번 울린 목소리는 사라진다"
        );
        let again = mixer.create(OUTPUT_RATE, 1, false);
        assert_eq!(again, id, "빈 자리를 다시 쓴다");
    }

    /// 흘려보내는 목소리는 이어 붙인 만큼 나고, 다 나면 다음 것을 기다린다.
    #[test]
    fn a_stream_voice_waits_for_more() {
        let mut mixer = Mixer::default();
        let id = mixer.create(OUTPUT_RATE, 1, true);
        mixer.play(id);
        mixer.write(id, &[100, 200, 300]);
        assert_eq!(mixer.pending_frames(id), 3);
        let mut out = vec![0i16; 2 * 2];
        mixer.mix(&mut out);
        assert_eq!(out, [100, 100, 200, 200]);
        assert_eq!(mixer.pending_frames(id), 1);
        mixer.mix(&mut out);
        assert_eq!(out, [300, 300, 0, 0]);
        assert!(!mixer.active());
        mixer.write(id, &[400]);
        mixer.mix(&mut out);
        assert_eq!(out, [400, 400, 0, 0]);
        assert_eq!(mixer.progress(id).2, 4);
    }

    /// 가져가는 창이 없으면 시계에 맞춰 흘러가 끝난다.
    #[test]
    fn without_a_device_sound_drains_by_the_clock() {
        let mut mixer = Mixer::default();
        let id = mixer.create(OUTPUT_RATE, 1, false);
        mixer.write(id, &tone(OUTPUT_RATE as usize));
        mixer.play(id);
        mixer.drain_by_clock(500_000_000);
        assert!(mixer.is_playing(id));
        mixer.drain_by_clock(1_100_000_000);
        assert!(!mixer.is_playing(id));
        let (frames, peak) = mixer.heard();
        assert!(frames >= u64::from(OUTPUT_RATE) - 4096 && peak == 8000);
    }

    /// WAV 파일을 읽고, 깨진 파일에서는 패닉하지 않고 오류를 낸다.
    #[test]
    fn wav_files_decode_and_damaged_ones_fail_cleanly() {
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF\0\0\0\0WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&8000u32.to_le_bytes());
        wav.extend_from_slice(&32000u32.to_le_bytes());
        wav.extend_from_slice(&4u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&8u32.to_le_bytes());
        for value in [1i16, -2, 3, -4] {
            wav.extend_from_slice(&value.to_le_bytes());
        }
        let decoded = decode(&wav).unwrap();
        assert_eq!((decoded.rate, decoded.channels), (8000, 2));
        assert_eq!(decoded.samples, [1, -2, 3, -4]);
        for cut in 0..wav.len() {
            let _ = decode(&wav[..cut]);
        }
        let mut junk = wav.clone();
        for at in 12..junk.len() {
            junk[at] = junk[at].wrapping_mul(31).wrapping_add(at as u8);
            let _ = decode(&junk);
        }
        assert!(decode(b"OggS but not really").is_err());
        assert!(decode(b"").is_err());
    }
}
