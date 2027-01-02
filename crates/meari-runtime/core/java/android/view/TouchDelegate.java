/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.graphics.Rect;

/** 뷰의 눌리는 넓이를 넓혀 주는 것. 메아리는 쓰지 않는다 (기억만 한다). */
public class TouchDelegate {
    public static final int ABOVE = 1;
    public static final int BELOW = 2;
    public static final int TO_LEFT = 4;
    public static final int TO_RIGHT = 8;

    private final Rect bounds;
    private final View delegateView;

    public TouchDelegate(Rect bounds, View delegateView) {
        this.bounds = bounds;
        this.delegateView = delegateView;
    }

    public boolean onTouchEvent(MotionEvent event) {
        return false;
    }
}
