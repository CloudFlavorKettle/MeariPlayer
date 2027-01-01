/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Rect;
import android.util.AttributeSet;
import dev.meari.android.Host;
import java.util.ArrayList;

/**
 * 앱이 직접 그리는 뷰. 앱은 getHolder()로 받은 것에서 Canvas를 빌려(lockCanvas) 그리고,
 * 돌려주면(unlockCanvasAndPost) 그 그림이 화면에 나온다. 뷰의 자리가 정해지면
 * 등록해 둔 Callback에 그릴 곳이 생겼다고 알린다.
 */
public class SurfaceView extends View {
    private final Holder holder = new Holder(this);

    public SurfaceView(Context context) {
        super(context);
        Host.makeSurface(this);
    }

    public SurfaceView(Context context, AttributeSet attrs) {
        super(context, attrs);
        Host.makeSurface(this);
    }

    public SurfaceView(Context context, AttributeSet attrs, int defStyleAttr) {
        super(context, attrs, defStyleAttr);
        Host.makeSurface(this);
    }

    public SurfaceHolder getHolder() {
        return holder;
    }

    /**
     * 런타임이 부른다: 그릴 곳이 생겼거나(created) 크기가 바뀌었다.
     */
    public final void dispatchSurfaceReady(boolean created, int width, int height) {
        // 알리는 도중에 목록이 바뀌어도 되게 베껴 둔다.
        SurfaceHolder.Callback[] callbacks =
                holder.callbacks.toArray(new SurfaceHolder.Callback[holder.callbacks.size()]);
        if (created) {
            for (SurfaceHolder.Callback callback : callbacks) {
                callback.surfaceCreated(holder);
            }
        }
        for (SurfaceHolder.Callback callback : callbacks) {
            callback.surfaceChanged(holder, PIXEL_FORMAT_RGBA_8888, width, height);
        }
    }

    /** android.graphics.PixelFormat.RGBA_8888. */
    private static final int PIXEL_FORMAT_RGBA_8888 = 1;

    private static final class Holder implements SurfaceHolder {
        final ArrayList<Callback> callbacks = new ArrayList<Callback>();
        private final SurfaceView view;

        Holder(SurfaceView view) {
            this.view = view;
        }

        @Override
        public void addCallback(Callback callback) {
            if (!callbacks.contains(callback)) {
                callbacks.add(callback);
            }
        }

        @Override
        public void removeCallback(Callback callback) {
            callbacks.remove(callback);
        }

        @Override
        public Canvas lockCanvas() {
            return Host.lockCanvas(view);
        }

        @Override
        public Canvas lockCanvas(Rect dirty) {
            return Host.lockCanvas(view);
        }

        @Override
        public void unlockCanvasAndPost(Canvas canvas) {
            if (canvas == null) {
                throw new IllegalArgumentException("canvas");
            }
            Host.unlockCanvasAndPost(view);
        }

        @Override
        public Rect getSurfaceFrame() {
            return new Rect(0, 0, view.getWidth(), view.getHeight());
        }

        @Override
        public void setFormat(int format) {
        }

        @Override
        public void setType(int type) {
        }
    }
}
