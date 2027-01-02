/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

import android.content.Context;
import android.util.AttributeSet;

/** 정해진 횟수만큼 오갔다가 제자리로 온다. */
public class CycleInterpolator implements Interpolator {
    private final float cycles;

    public CycleInterpolator(float cycles) {
        this.cycles = cycles;
    }

    public CycleInterpolator(Context context, AttributeSet attrs) {
        cycles = 1f;
    }

    public float getInterpolation(float t) {
        return (float) Math.sin(2 * cycles * Math.PI * t);
    }
}
