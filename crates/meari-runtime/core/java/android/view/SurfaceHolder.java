/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.graphics.Canvas;
import android.graphics.Rect;

/** SurfaceView가 그릴 곳을 쥐고 있는 것. */
public interface SurfaceHolder {
    interface Callback {
        void surfaceCreated(SurfaceHolder holder);

        void surfaceChanged(SurfaceHolder holder, int format, int width, int height);

        void surfaceDestroyed(SurfaceHolder holder);
    }

    void addCallback(Callback callback);

    void removeCallback(Callback callback);

    /** 그릴 곳의 Canvas를 받는다. 아직 그릴 곳이 없으면 null. 다 그리면 돌려줘야 한다. */
    Canvas lockCanvas();

    /** 바뀔 부분만 알려 주는 방식. 여기서는 전체를 내준다. */
    Canvas lockCanvas(Rect dirty);

    /** 다 그린 Canvas를 돌려주고, 그린 것을 화면에 보이게 한다. */
    void unlockCanvasAndPost(Canvas canvas);

    /** 그릴 곳의 크기 (왼쪽 위가 0, 0). */
    Rect getSurfaceFrame();

    /** 점의 저장 방식을 고른다. 여기서는 한 가지뿐이라 하는 일이 없다. */
    void setFormat(int format);

    /** 옛 안드로이드에서 쓰던 설정. 하는 일이 없다. */
    void setType(int type);
}
