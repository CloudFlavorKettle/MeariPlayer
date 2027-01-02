/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

import android.content.Context;
import android.util.AttributeSet;

/** 빠르게 시작해 느려진다. */
public class DecelerateInterpolator implements Interpolator {
    private final float factor;

    public DecelerateInterpolator() {
        this(1f);
    }

    public DecelerateInterpolator(float factor) {
        this.factor = factor;
    }

    public DecelerateInterpolator(Context context, AttributeSet attrs) {
        factor = 1f;
    }

    public float getInterpolation(float t) {
        return factor == 1f ? 1f - (1f - t) * (1f - t)
                : (float) (1.0 - Math.pow(1f - t, 2 * factor));
    }
}
