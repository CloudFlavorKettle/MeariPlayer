/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

import dev.meari.android.Host;

/**
 * 진동. 이 컴퓨터에는 진동이 없어서 아무 일도 하지 않는다 (앱이 물으면 없다고 답하고,
 * 그래도 울리라고 하면 알림만 남긴다).
 */
public class Vibrator {
    public boolean hasVibrator() {
        return false;
    }

    public boolean hasAmplitudeControl() {
        return false;
    }

    public void vibrate(long milliseconds) {
        Host.notice("Vibrator.vibrate (이 컴퓨터에는 진동이 없음)");
    }

    public void vibrate(long[] pattern, int repeat) {
        Host.notice("Vibrator.vibrate (이 컴퓨터에는 진동이 없음)");
    }

    public void vibrate(VibrationEffect vibe) {
        Host.notice("Vibrator.vibrate (이 컴퓨터에는 진동이 없음)");
    }

    public void vibrate(VibrationEffect vibe, android.media.AudioAttributes attributes) {
        Host.notice("Vibrator.vibrate (이 컴퓨터에는 진동이 없음)");
    }

    public void vibrate(VibrationEffect vibe, VibrationAttributes attributes) {
        Host.notice("Vibrator.vibrate (이 컴퓨터에는 진동이 없음)");
    }

    public void cancel() {
    }
}
