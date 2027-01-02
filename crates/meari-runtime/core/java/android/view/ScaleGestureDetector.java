/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.content.Context;
import android.os.Handler;

/**
 * 두 손가락으로 벌리고 오므리는 몸짓. 메아리의 터치는 손가락 하나(마우스)뿐이라 이 몸짓은
 * 일어나지 않는다: 터치를 받기만 하고 듣는 이를 부르지 않는다.
 */
public class ScaleGestureDetector {
    public interface OnScaleGestureListener {
        boolean onScale(ScaleGestureDetector detector);

        boolean onScaleBegin(ScaleGestureDetector detector);

        void onScaleEnd(ScaleGestureDetector detector);
    }

    public static class SimpleOnScaleGestureListener implements OnScaleGestureListener {
        public boolean onScale(ScaleGestureDetector detector) {
            return false;
        }

        public boolean onScaleBegin(ScaleGestureDetector detector) {
            return true;
        }

        public void onScaleEnd(ScaleGestureDetector detector) {
        }
    }

    private float focusX;
    private float focusY;
    private boolean quickScale;

    public ScaleGestureDetector(Context context, OnScaleGestureListener listener) {
    }

    public ScaleGestureDetector(Context context, OnScaleGestureListener listener,
            Handler handler) {
    }

    public boolean onTouchEvent(MotionEvent event) {
        focusX = event.getX();
        focusY = event.getY();
        return true;
    }

    public boolean isInProgress() {
        return false;
    }

    public float getFocusX() {
        return focusX;
    }

    public float getFocusY() {
        return focusY;
    }

    public float getScaleFactor() {
        return 1f;
    }

    public float getCurrentSpan() {
        return 0f;
    }

    public float getPreviousSpan() {
        return 0f;
    }

    public float getCurrentSpanX() {
        return 0f;
    }

    public float getCurrentSpanY() {
        return 0f;
    }

    public long getTimeDelta() {
        return 0;
    }

    public long getEventTime() {
        return 0;
    }

    public void setQuickScaleEnabled(boolean scales) {
        quickScale = scales;
    }

    public boolean isQuickScaleEnabled() {
        return quickScale;
    }
}
