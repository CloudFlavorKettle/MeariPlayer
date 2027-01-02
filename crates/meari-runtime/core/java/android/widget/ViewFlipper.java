/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.os.Handler;
import android.os.Looper;

/** 자식들을 정한 시간마다 차례로 넘겨 보여 주는 틀. */
public class ViewFlipper extends ViewAnimator {
    private int interval = 3000;
    private boolean flipping;
    private int run;
    private Handler handler;

    public ViewFlipper(android.content.Context context) {
        super(context);
    }

    public ViewFlipper(android.content.Context context, android.util.AttributeSet attrs) {
        super(context, attrs);
    }

    public void setFlipInterval(int milliseconds) {
        interval = milliseconds;
    }

    public int getFlipInterval() {
        return interval;
    }

    public void startFlipping() {
        if (flipping) {
            return;
        }
        flipping = true;
        schedule();
    }

    private void schedule() {
        if (handler == null) {
            handler = new Handler(Looper.getMainLooper());
        }
        final int mine = ++run;
        handler.postDelayed(new Runnable() {
            public void run() {
                if (flipping && mine == run) {
                    showNext();
                    schedule();
                }
            }
        }, Math.max(1, interval));
    }

    public void stopFlipping() {
        flipping = false;
        run++;
    }

    public boolean isFlipping() {
        return flipping;
    }

    public void setAutoStart(boolean autoStart) {
        if (autoStart) {
            startFlipping();
        }
    }

    public boolean isAutoStart() {
        return false;
    }
}
