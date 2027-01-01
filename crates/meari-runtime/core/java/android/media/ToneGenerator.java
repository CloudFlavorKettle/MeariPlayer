/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.media;

import dev.meari.android.Host;

/**
 * 신호음 (전화기 단추 소리, 삑 소리). 단추 소리 16가지와 삑 소리 몇 가지만 제 높이로
 * 나고, 나머지 신호음은 모두 같은 "삑"이다.
 */
public class ToneGenerator {
    public static final int TONE_DTMF_0 = 0;
    public static final int TONE_DTMF_1 = 1;
    public static final int TONE_DTMF_2 = 2;
    public static final int TONE_DTMF_3 = 3;
    public static final int TONE_DTMF_4 = 4;
    public static final int TONE_DTMF_5 = 5;
    public static final int TONE_DTMF_6 = 6;
    public static final int TONE_DTMF_7 = 7;
    public static final int TONE_DTMF_8 = 8;
    public static final int TONE_DTMF_9 = 9;
    public static final int TONE_DTMF_S = 10;
    public static final int TONE_DTMF_P = 11;
    public static final int TONE_DTMF_A = 12;
    public static final int TONE_DTMF_B = 13;
    public static final int TONE_DTMF_C = 14;
    public static final int TONE_DTMF_D = 15;
    public static final int TONE_SUP_DIAL = 16;
    public static final int TONE_SUP_BUSY = 17;
    public static final int TONE_SUP_ERROR = 21;
    public static final int TONE_PROP_BEEP = 24;
    public static final int TONE_PROP_ACK = 25;
    public static final int TONE_PROP_NACK = 26;
    public static final int TONE_PROP_PROMPT = 27;
    public static final int TONE_PROP_BEEP2 = 28;
    public static final int TONE_CDMA_ALERT_CALL_GUARD = 93;
    public static final int MAX_VOLUME = 100;
    public static final int MIN_VOLUME = 0;

    private static final int RATE = 22050;
    // 전화기 단추 소리: 낮은 높이와 높은 높이 하나씩을 섞는다.
    private static final int[] LOW = {941, 697, 697, 697, 770, 770, 770, 852, 852, 852,
            941, 941, 697, 770, 852, 941};
    private static final int[] HIGH = {1336, 1209, 1336, 1477, 1209, 1336, 1477, 1209, 1336,
            1477, 1209, 1477, 1633, 1633, 1633, 1633};

    private final float volume;
    private int voice;

    public ToneGenerator(int streamType, int volume) {
        this.volume = Math.max(0, Math.min(MAX_VOLUME, volume)) / (float) MAX_VOLUME;
    }

    public boolean startTone(int toneType) {
        return startTone(toneType, -1);
    }

    /** 신호음을 낸다. durationMs가 음수면 그 신호음의 보통 길이만큼. */
    public boolean startTone(int toneType, int durationMs) {
        stopTone();
        int first;
        int second = 0;
        int usual;
        if (toneType >= TONE_DTMF_0 && toneType <= TONE_DTMF_D) {
            first = LOW[toneType];
            second = HIGH[toneType];
            usual = 150;
        } else if (toneType == TONE_PROP_BEEP) {
            first = 400;
            usual = 35;
        } else if (toneType == TONE_PROP_ACK || toneType == TONE_PROP_BEEP2) {
            first = 400;
            usual = 200;
        } else if (toneType == TONE_PROP_NACK || toneType == TONE_SUP_ERROR) {
            first = 300;
            usual = 400;
        } else if (toneType == TONE_SUP_DIAL) {
            first = 350;
            second = 440;
            usual = 1000;
        } else {
            first = 440;
            usual = 200;
        }
        int millis = durationMs < 0 ? usual : Math.min(durationMs, 10000);
        int count = Math.max(1, RATE * millis / 1000);
        short[] samples = new short[count];
        for (int i = 0; i < count; i++) {
            double t = i / (double) RATE;
            double wave = Math.sin(2 * Math.PI * first * t);
            if (second != 0) {
                wave = (wave + Math.sin(2 * Math.PI * second * t)) / 2;
            }
            // 처음과 끝을 살짝 줄여 "틱" 소리가 나지 않게 한다.
            double edge = Math.min(1.0, Math.min(i, count - 1 - i) / 80.0);
            samples[i] = (short) (wave * edge * 12000);
        }
        voice = Host.audioNew(RATE, 1, false);
        if (voice == 0) {
            return false;
        }
        Host.audioWrite(voice, samples, 0, count);
        Host.audioVolume(voice, volume, volume);
        Host.audioPlay(voice);
        return true;
    }

    public void stopTone() {
        if (voice != 0) {
            Host.audioRelease(voice);
            voice = 0;
        }
    }

    public void release() {
        stopTone();
    }

    public final int getAudioSessionId() {
        return voice;
    }
}
