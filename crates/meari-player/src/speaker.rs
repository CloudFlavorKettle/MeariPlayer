//! 앱의 소리를 윈도우의 스피커로 내보낸다 (waveOut).
//!
//! 런타임이 섞어 주는 소리(44.1kHz, 스테레오, 16비트)를 짧은 토막(20밀리초)으로 받아
//! 소리 장치의 줄에 세운다. 줄에는 토막 몇 개만 세워 두므로 앱이 낸 소리는 0.1초쯤 뒤에
//! 들린다. 창의 메시지 처리 사이사이에 [`Speaker::pump`]를 불러 빈 토막을 다시 채운다.

use std::mem::size_of;
use std::ptr::null_mut;

use meari_runtime::audio::OUTPUT_RATE;
use meari_runtime::App;
use windows_sys::Win32::Media::Audio::{
    waveOutClose, waveOutOpen, waveOutPrepareHeader, waveOutReset, waveOutUnprepareHeader,
    waveOutWrite, CALLBACK_NULL, HWAVEOUT, WAVEFORMATEX, WAVEHDR, WAVE_FORMAT_PCM, WAVE_MAPPER,
    WHDR_DONE,
};

/// 토막 하나의 길이 (틀 수): 20밀리초.
const CHUNK_FRAMES: usize = OUTPUT_RATE as usize / 50;
/// 줄에 세워 두는 토막 수. 많을수록 끊김에 강하지만 소리가 늦게 들린다.
const CHUNKS: usize = 6;

struct Chunk {
    // 장치가 이 주소들을 들고 있으므로 Box로 자리를 고정한다.
    header: Box<WAVEHDR>,
    samples: Box<[i16]>,
    /// 장치의 줄에 서 있는가.
    queued: bool,
}

/// 열려 있는 소리 장치.
pub struct Speaker {
    handle: HWAVEOUT,
    chunks: Vec<Chunk>,
}

impl Speaker {
    /// 기본 소리 장치를 연다. 장치가 없거나 열 수 없으면 `None`.
    pub fn open() -> Option<Speaker> {
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 2,
            nSamplesPerSec: OUTPUT_RATE,
            nAvgBytesPerSec: OUTPUT_RATE * 4,
            nBlockAlign: 4,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let mut handle: HWAVEOUT = null_mut();
        // SAFETY: handle과 format은 이 호출 동안 살아 있다. 콜백은 쓰지 않는다.
        let opened = unsafe { waveOutOpen(&mut handle, WAVE_MAPPER, &format, 0, 0, CALLBACK_NULL) };
        if opened != 0 || handle.is_null() {
            return None;
        }
        let mut speaker = Speaker {
            handle,
            chunks: Vec::new(),
        };
        for _ in 0..CHUNKS {
            let mut samples = vec![0i16; CHUNK_FRAMES * 2].into_boxed_slice();
            let mut header = Box::new(WAVEHDR {
                lpData: samples.as_mut_ptr().cast(),
                dwBufferLength: (samples.len() * size_of::<i16>()) as u32,
                dwBytesRecorded: 0,
                dwUser: 0,
                dwFlags: 0,
                dwLoops: 0,
                lpNext: null_mut(),
                reserved: 0,
            });
            // SAFETY: header와 samples는 Box라 자리가 바뀌지 않고, Speaker가 닫힐 때까지
            // 살아 있다 (Drop이 장치를 먼저 멈춘다).
            let prepared =
                unsafe { waveOutPrepareHeader(handle, &mut *header, size_of::<WAVEHDR>() as u32) };
            if prepared != 0 {
                return None;
            }
            speaker.chunks.push(Chunk {
                header,
                samples,
                queued: false,
            });
        }
        Some(speaker)
    }

    /// 다 나간 토막을 앱의 다음 소리로 채워 다시 줄에 세운다.
    pub fn pump(&mut self, app: &mut App) {
        for chunk in &mut self.chunks {
            // WAVEHDR는 빈틈없이 채운 구조체라 필드를 값으로 읽는다.
            let flags = chunk.header.dwFlags;
            if chunk.queued && flags & WHDR_DONE != 0 {
                chunk.queued = false;
            }
            if chunk.queued || !app.audio_active() || !app.mix_audio(&mut chunk.samples) {
                continue;
            }
            // SAFETY: 준비해 둔 머리말이고, 줄에 서 있지 않다.
            let written = unsafe {
                waveOutWrite(self.handle, &mut *chunk.header, size_of::<WAVEHDR>() as u32)
            };
            chunk.queued = written == 0;
        }
    }

    /// 아직 나가고 있는 토막이 있는가.
    pub fn busy(&self) -> bool {
        self.chunks.iter().any(|chunk| chunk.queued)
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        // SAFETY: 장치를 멈추면 줄에 선 토막이 모두 돌아온다. 그 뒤에 머리말을 풀고 닫는다.
        unsafe {
            waveOutReset(self.handle);
            for chunk in &mut self.chunks {
                waveOutUnprepareHeader(
                    self.handle,
                    &mut *chunk.header,
                    size_of::<WAVEHDR>() as u32,
                );
            }
            waveOutClose(self.handle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Speaker;

    /// 소리 장치가 있든 없든(CI와 Wine에는 보통 없다) 열고 닫는 데 문제가 없다.
    #[test]
    fn opening_and_closing_is_safe_with_or_without_a_device() {
        let speaker = Speaker::open();
        if let Some(speaker) = &speaker {
            assert!(!speaker.busy());
        }
        drop(speaker);
    }
}
