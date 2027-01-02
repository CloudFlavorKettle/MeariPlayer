/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

import android.content.Context;
import android.util.AttributeSet;

/** 느리게 시작해 빨라졌다가 느리게 끝난다. */
public class AccelerateDecelerateInterpolator implements Interpolator {
    public AccelerateDecelerateInterpolator() {
    }

    public AccelerateDecelerateInterpolator(Context context, AttributeSet attrs) {
    }

    public float getInterpolation(float t) {
        return (float) (Math.cos((t + 1) * Math.PI) / 2.0) + 0.5f;
    }
}
