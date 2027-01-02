/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

import android.content.Context;
import android.util.AttributeSet;

/** 끝을 조금 지나쳤다가 돌아온다. */
public class OvershootInterpolator implements Interpolator {
    private final float tension;

    public OvershootInterpolator() {
        this(2f);
    }

    public OvershootInterpolator(float tension) {
        this.tension = tension;
    }

    public OvershootInterpolator(Context context, AttributeSet attrs) {
        tension = 2f;
    }

    public float getInterpolation(float t) {
        t -= 1f;
        return t * t * ((tension + 1) * t + tension) + 1f;
    }
}
