/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

import android.content.Context;
import android.util.AttributeSet;

/** 끝에서 통통 튄다. */
public class BounceInterpolator implements Interpolator {
    public BounceInterpolator() {
    }

    private static float bounce(float t) {
        return t * t * 8f;
    }

    public BounceInterpolator(Context context, AttributeSet attrs) {
    }

    public float getInterpolation(float t) {
        t *= 1.1226f;
        if (t < 0.3535f) {
            return bounce(t);
        } else if (t < 0.7408f) {
            return bounce(t - 0.54719f) + 0.7f;
        } else if (t < 0.9644f) {
            return bounce(t - 0.8526f) + 0.9f;
        }
        return bounce(t - 1.0435f) + 0.95f;
    }
}
