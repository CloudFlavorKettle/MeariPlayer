/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

import android.os.Handler;
import android.os.Looper;

/**
 * 옛 방식의 뷰 움직임. 메아리는 이 움직임을 그리지 않는다: 뷰는 그대로이고, 시작과 끝의
 * 알림만 제때 온다 (끝은 걸리는 시간이 지난 뒤).
 */
public abstract class Animation implements Cloneable {
    public static final int INFINITE = -1;
    public static final int RESTART = 1;
    public static final int REVERSE = 2;
    public static final int START_ON_FIRST_FRAME = -1;
    public static final int ABSOLUTE = 0;
    public static final int RELATIVE_TO_SELF = 1;
    public static final int RELATIVE_TO_PARENT = 2;
    public static final int ZORDER_NORMAL = 0;
    public static final int ZORDER_TOP = 1;
    public static final int ZORDER_BOTTOM = -1;

    public interface AnimationListener {
        void onAnimationStart(Animation animation);

        void onAnimationEnd(Animation animation);

        void onAnimationRepeat(Animation animation);
    }

    private long duration;
    private long startOffset;
    private int repeatCount;
    private int repeatMode = RESTART;
    private boolean fillAfter;
    private boolean fillBefore = true;
    private boolean fillEnabled;
    private Interpolator interpolator;
    private AnimationListener listener;
    private boolean started;
    private boolean ended;
    private int run;

    public Animation() {
    }

    public Animation(android.content.Context context, android.util.AttributeSet attrs) {
    }

    public void reset() {
        started = false;
        ended = false;
        run++;
    }

    public void cancel() {
        if (started && !ended) {
            ended = true;
            run++;
            if (listener != null) {
                listener.onAnimationEnd(this);
            }
        }
    }

    public boolean isInitialized() {
        return true;
    }

    public void initialize(int width, int height, int parentWidth, int parentHeight) {
    }

    public void setInterpolator(android.content.Context context, int resID) {
    }

    public void setInterpolator(Interpolator i) {
        interpolator = i;
    }

    public Interpolator getInterpolator() {
        return interpolator;
    }

    public void setStartOffset(long startOffset) {
        this.startOffset = startOffset;
    }

    public long getStartOffset() {
        return startOffset;
    }

    public void setDuration(long durationMillis) {
        if (durationMillis < 0) {
            throw new IllegalArgumentException("Animation duration cannot be negative");
        }
        duration = durationMillis;
    }

    public long getDuration() {
        return duration;
    }

    public void restrictDuration(long durationMillis) {
        if (duration > durationMillis) {
            duration = durationMillis;
        }
    }

    public void scaleCurrentDuration(float scale) {
        duration = (long) (duration * scale);
    }

    public void setStartTime(long startTimeMillis) {
    }

    public void start() {
        begin();
    }

    public void startNow() {
        begin();
    }

    public void setRepeatMode(int repeatMode) {
        this.repeatMode = repeatMode;
    }

    public int getRepeatMode() {
        return repeatMode;
    }

    public void setRepeatCount(int repeatCount) {
        this.repeatCount = repeatCount < 0 ? INFINITE : repeatCount;
    }

    public int getRepeatCount() {
        return repeatCount;
    }

    public void setFillEnabled(boolean fillEnabled) {
        this.fillEnabled = fillEnabled;
    }

    public boolean isFillEnabled() {
        return fillEnabled;
    }

    public void setFillBefore(boolean fillBefore) {
        this.fillBefore = fillBefore;
    }

    public boolean getFillBefore() {
        return fillBefore;
    }

    public void setFillAfter(boolean fillAfter) {
        this.fillAfter = fillAfter;
    }

    public boolean getFillAfter() {
        return fillAfter;
    }

    public void setZAdjustment(int zAdjustment) {
    }

    public void setBackgroundColor(int bg) {
    }

    public void setDetachWallpaper(boolean detachWallpaper) {
    }

    public boolean willChangeTransformationMatrix() {
        return true;
    }

    public boolean willChangeBounds() {
        return true;
    }

    public void setAnimationListener(AnimationListener listener) {
        this.listener = listener;
    }

    public boolean hasStarted() {
        return started;
    }

    public boolean hasEnded() {
        return ended;
    }

    public long computeDurationHint() {
        return (startOffset + duration) * (repeatCount < 0 ? 1 : repeatCount + 1);
    }

    protected Animation clone() throws CloneNotSupportedException {
        Animation copy = (Animation) super.clone();
        copy.started = false;
        copy.ended = false;
        return copy;
    }

    /**
     * 뷰가 이 움직임을 시작한다 (View.startAnimation이 부른다). 시작을 알리고, 걸리는 시간이
     * 지나면 끝을 알린다. 끝없이 되풀이하는 것은 끝을 알리지 않는다.
     */
    public void begin() {
        run++;
        started = true;
        ended = false;
        final int mine = run;
        Handler handler = new Handler(Looper.getMainLooper());
        handler.postDelayed(new Runnable() {
            public void run() {
                if (mine != run || ended) {
                    return;
                }
                if (listener != null) {
                    listener.onAnimationStart(Animation.this);
                }
                if (repeatCount == INFINITE) {
                    return;
                }
                new Handler(Looper.getMainLooper()).postDelayed(new Runnable() {
                    public void run() {
                        if (mine != run || ended) {
                            return;
                        }
                        ended = true;
                        if (listener != null) {
                            listener.onAnimationEnd(Animation.this);
                        }
                    }
                }, computeDurationHint() - startOffset);
            }
        }, startOffset);
    }
}
