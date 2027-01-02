/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

import android.content.Context;
import android.util.AttributeSet;

/** 뒤로 조금 물러났다가 나아간다. */
public class AnticipateInterpolator implements Interpolator {
    private final float tension;

    public AnticipateInterpolator() {
        this(2f);
    }

    public AnticipateInterpolator(float tension) {
        this.tension = tension;
    }

    public AnticipateInterpolator(Context context, AttributeSet attrs) {
        tension = 2f;
    }

    public float getInterpolation(float t) {
        return t * t * ((tension + 1) * t - tension);
    }
}
