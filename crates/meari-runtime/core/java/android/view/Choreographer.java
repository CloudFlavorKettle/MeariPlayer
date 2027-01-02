/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import dev.meari.android.Host;
import java.util.ArrayList;

/**
 * 화면을 그릴 박자에 맞춰 일을 불러 주는 것. 메아리에는 화면의 박자가 따로 없어서 16밀리초
 * 뒤에 메인 스레드에서 부른다 (초당 60번쯤).
 */
public final class Choreographer {
    public interface FrameCallback {
        void doFrame(long frameTimeNanos);
    }

    private static final long FRAME_MILLIS = 16;
    private static final Choreographer INSTANCE = new Choreographer();

    private final ArrayList<FrameCallback> callbacks = new ArrayList<FrameCallback>();
    private final ArrayList<Runnable> posted = new ArrayList<Runnable>();

    private Choreographer() {
    }

    public static Choreographer getInstance() {
        return INSTANCE;
    }

    public void postFrameCallback(FrameCallback callback) {
        postFrameCallbackDelayed(callback, 0);
    }

    public void postFrameCallbackDelayed(final FrameCallback callback, long delayMillis) {
        if (callback == null) {
            throw new IllegalArgumentException("callback must not be null");
        }
        Runnable run = new Runnable() {
            public void run() {
                int at;
                synchronized (callbacks) {
                    at = posted.indexOf(this);
                    if (at < 0) {
                        return;
                    }
                    posted.remove(at);
                    callbacks.remove(at);
                }
                callback.doFrame(System.nanoTime());
            }
        };
        synchronized (callbacks) {
            callbacks.add(callback);
            posted.add(run);
        }
        Host.postToMain(run, FRAME_MILLIS + Math.max(0, delayMillis));
    }

    public void removeFrameCallback(FrameCallback callback) {
        synchronized (callbacks) {
            for (int i = callbacks.size() - 1; i >= 0; i--) {
                if (callbacks.get(i) == callback) {
                    Host.removeFromMain(posted.get(i));
                    callbacks.remove(i);
                    posted.remove(i);
                }
            }
        }
    }
}
