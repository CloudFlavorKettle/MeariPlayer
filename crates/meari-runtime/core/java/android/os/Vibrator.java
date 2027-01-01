/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/** 진동. 이 컴퓨터에는 진동이 없어서 아무 일도 하지 않는다. */
public class Vibrator {
    public boolean hasVibrator() {
        return false;
    }

    public void vibrate(long milliseconds) {
    }

    public void vibrate(long[] pattern, int repeat) {
    }

    public void cancel() {
    }
}
