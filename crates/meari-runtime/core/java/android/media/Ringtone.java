/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.media;

import dev.meari.android.Host;

/**
 * 벨소리. 메아리에는 폰의 벨소리 파일이 없어서, 어떤 벨소리를 고르든 메아리가 만든
 * 종소리("딩" 세 번) 하나가 난다. 고른 것이 없으면(빈 주소) 소리가 나지 않는다.
 */
public class Ringtone {
    /** 메아리의 종소리를 가리키는 주소. */
    static final String BELL = "content://settings/system/ringtone";

    private static final int RATE = 22050;
    private final boolean silent;
    private int voice;

    Ringtone(boolean silent) {
        this.silent = silent;
    }

    /** 종소리: 두 높이가 섞인 소리가 잦아드는 "딩"을 세 번. */
    private static short[] bell() {
        int one = RATE * 45 / 100;
        short[] samples = new short[one * 3];
        for (int ring = 0; ring < 3; ring++) {
            for (int i = 0; i < one; i++) {
                double t = i / (double) RATE;
                double fade = Math.exp(-t * 7);
                double wave = Math.sin(2 * Math.PI * 880 * t) * 0.6
                        + Math.sin(2 * Math.PI * 1320 * t) * 0.3
                        + Math.sin(2 * Math.PI * 2640 * t) * 0.1;
                // 맨 앞은 살짝 올려 "틱" 소리가 나지 않게 한다.
                double attack = Math.min(1.0, i / 60.0);
                samples[ring * one + i] = (short) (wave * fade * attack * 14000);
            }
        }
        return samples;
    }

    public void play() {
        if (silent) {
            return;
        }
        if (voice == 0) {
            voice = Host.audioNew(RATE, 1, false);
            short[] samples = bell();
            Host.audioWrite(voice, samples, 0, samples.length);
        }
        Host.audioSeek(voice, 0);
        Host.audioPlay(voice);
    }

    public void stop() {
        if (voice != 0) {
            Host.audioStop(voice, true);
        }
    }

    public boolean isPlaying() {
        return voice != 0 && Host.audioPlaying(voice);
    }

    public String getTitle(android.content.Context context) {
        return silent ? "소리 없음" : "메아리 종소리";
    }

    public void setStreamType(int streamType) {
    }

    public int getStreamType() {
        return AudioManager.STREAM_RING;
    }
}
