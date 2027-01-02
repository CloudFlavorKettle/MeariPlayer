/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

import android.content.Context;
import android.util.AttributeSet;

/** 느리게 시작해 빨라진다. */
public class AccelerateInterpolator implements Interpolator {
    private final float factor;

    public AccelerateInterpolator() {
        this(1f);
    }

    public AccelerateInterpolator(float factor) {
        this.factor = factor;
    }

    public AccelerateInterpolator(Context context, AttributeSet attrs) {
        factor = 1f;
    }

    public float getInterpolation(float t) {
        return factor == 1f ? t * t : (float) Math.pow(t, 2 * factor);
    }
}
