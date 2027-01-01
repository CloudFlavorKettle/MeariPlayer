/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.content.Context;
import android.util.AttributeSet;
import java.util.ArrayList;

/**
 * 앱이 다른 스레드에서 직접 그리는 뷰. 지금은 자리만 차지한다: 그릴 곳을 건네주는 일은
 * 아직 없어서, 등록한 Callback은 불리지 않는다.
 */
public class SurfaceView extends View {
    private final Holder holder = new Holder();

    public SurfaceView(Context context) {
        super(context);
    }

    public SurfaceView(Context context, AttributeSet attrs) {
        super(context, attrs);
    }

    public SurfaceView(Context context, AttributeSet attrs, int defStyleAttr) {
        super(context, attrs, defStyleAttr);
    }

    public SurfaceHolder getHolder() {
        return holder;
    }

    private static final class Holder implements SurfaceHolder {
        final ArrayList<Callback> callbacks = new ArrayList<Callback>();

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
    }
}
