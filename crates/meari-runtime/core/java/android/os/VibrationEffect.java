/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/** 진동의 모양. 이 컴퓨터에는 진동이 없어서 모양을 담기만 한다. */
public abstract class VibrationEffect {
    public static final int DEFAULT_AMPLITUDE = -1;
    public static final int EFFECT_CLICK = 0;
    public static final int EFFECT_DOUBLE_CLICK = 1;
    public static final int EFFECT_TICK = 2;
    public static final int EFFECT_HEAVY_CLICK = 5;

    private static final class Plain extends VibrationEffect {
    }

    VibrationEffect() {
    }

    public static VibrationEffect createOneShot(long milliseconds, int amplitude) {
        if (milliseconds <= 0) {
            throw new IllegalArgumentException("duration must be positive (duration="
                    + milliseconds + ")");
        }
        return new Plain();
    }

    public static VibrationEffect createWaveform(long[] timings, int repeat) {
        return new Plain();
    }

    public static VibrationEffect createWaveform(long[] timings, int[] amplitudes, int repeat) {
        return new Plain();
    }

    public static VibrationEffect createPredefined(int effectId) {
        return new Plain();
    }
}
