/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

import android.os.Handler;
import android.os.Looper;
import dev.meari.android.Host;

/**
 * 옛 방식의 뷰 움직임. 뷰의 자리와 크기는 그대로 두고, 도는 동안 그려지는 모양만 바꾼다
 * (비침과 변환). 16밀리초마다 메인 스레드에서 지금의 모양을 셈해 뷰에 걸어 둔다.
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
        if (attrs != null) {
            duration = Math.max(0, attrs.getAttributeIntValue(null, "duration", 0));
            startOffset = Math.max(0, attrs.getAttributeIntValue(null, "startOffset", 0));
            fillAfter = attrs.getAttributeBooleanValue(null, "fillAfter", false);
            fillBefore = attrs.getAttributeBooleanValue(null, "fillBefore", true);
            fillEnabled = attrs.getAttributeBooleanValue(null, "fillEnabled", false);
            setRepeatCount(attrs.getAttributeIntValue(null, "repeatCount", 0));
            repeatMode = attrs.getAttributeIntValue(null, "repeatMode", RESTART);
        }
    }

    /** XML에 적힌 길이: 그냥 수·크기(ABSOLUTE), "50%"(자기 크기의 몫), "50%p"(부모의 몫). */
    static float[] amount(android.util.AttributeSet attrs, String name, float fallback) {
        float[] result = {ABSOLUTE, fallback};
        String text = attrs == null ? null : attrs.getAttributeValue(null, name);
        if (text == null) {
            return result;
        }
        text = text.trim();
        float divide = 1;
        if (text.endsWith("%p")) {
            result[0] = RELATIVE_TO_PARENT;
            text = text.substring(0, text.length() - 2);
            divide = 100;
        } else if (text.endsWith("%")) {
            result[0] = RELATIVE_TO_SELF;
            text = text.substring(0, text.length() - 1);
            divide = 100;
        } else {
            int end = text.length();
            while (end > 0 && Character.isLetter(text.charAt(end - 1))) {
                end--;
            }
            text = text.substring(0, end);
        }
        try {
            result[1] = Float.parseFloat(text) / divide;
        } catch (NumberFormatException e) {
            result[0] = ABSOLUTE;
            result[1] = fallback;
        }
        return result;
    }

    /** 종류에 따라 값을 픽셀로. */
    static float resolve(int type, float value, int size, int parentSize) {
        if (type == RELATIVE_TO_SELF) {
            return value * size;
        }
        if (type == RELATIVE_TO_PARENT) {
            return value * parentSize;
        }
        return value;
    }

    /**
     * 움직임의 어느 때(0~1, 빠르기 곡선을 거친 값)의 모양을 `shape`에 곱해 넣는다.
     * shape[0]은 비침, shape[1..7]은 뷰의 왼쪽 위를 원점으로 한 변환(a, b, c, d, e, f)이다.
     */
    protected void shapeAt(float time, float[] shape, int width, int height, int parentWidth,
            int parentHeight) {
    }

    /** shape의 변환 뒤에(화면 쪽에서) 변환 하나를 더 건다. */
    static void then(float[] shape, float a, float b, float c, float d, float e, float f) {
        float p = shape[1];
        float q = shape[2];
        float r = shape[3];
        float s = shape[4];
        float t = shape[5];
        float u = shape[6];
        shape[1] = a * p + c * q;
        shape[2] = b * p + d * q;
        shape[3] = a * r + c * s;
        shape[4] = b * r + d * s;
        shape[5] = a * t + c * u + e;
        shape[6] = b * t + d * u + f;
    }

    /** 시작한 뒤 `elapsed`밀리초(미루는 시간 포함)가 지났을 때의 모양. 그릴 것이 없으면 false. */
    boolean shapeAfter(long elapsed, float[] shape, int width, int height, int parentWidth,
            int parentHeight) {
        long local = elapsed - startOffset;
        if (local < 0) {
            if (!fillBefore) {
                return false;
            }
            local = 0;
        }
        float time;
        if (duration <= 0) {
            time = 1;
        } else {
            long round = local / duration;
            boolean over = repeatCount != INFINITE && round > repeatCount;
            if (over) {
                if (!fillAfter) {
                    return false;
                }
                round = repeatCount;
                time = 1;
            } else {
                time = (local - round * duration) / (float) duration;
            }
            if (repeatMode == REVERSE && round % 2 == 1) {
                time = 1 - time;
            }
        }
        Interpolator curve = interpolator;
        if (curve != null) {
            time = curve.getInterpolation(time);
        } else {
            // 정하지 않았으면 폰에서처럼 천천히 시작해 천천히 끝난다.
            time = (float) (Math.cos((time + 1) * Math.PI) / 2.0) + 0.5f;
        }
        shapeAt(time, shape, width, height, parentWidth, parentHeight);
        return true;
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
            if (target != null) {
                Host.clearMotion(target);
                target = null;
            }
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

    /** 지금 이 움직임이 걸려 있는 뷰. */
    private android.view.View target;

    /** 뷰 없이 시작한다: 알림만 제때 온다. */
    public void begin() {
        begin(null);
    }

    /**
     * 뷰가 이 움직임을 시작한다 (View.startAnimation이 부른다). 시작을 알리고, 16밀리초마다
     * 모양을 뷰에 걸고, 걸리는 시간이 지나면 끝을 알린다. 끝없이 되풀이하는 것은 끝을 알리지
     * 않는다. 끝난 뒤에는 모양을 거둔다 (`fillAfter`면 마지막 모양으로 남긴다).
     */
    public void begin(final android.view.View view) {
        if (target != null && target != view) {
            Host.clearMotion(target);
        }
        run++;
        started = true;
        ended = false;
        target = view;
        final int mine = run;
        final long from = android.os.SystemClock.uptimeMillis();
        final long total = repeatCount == INFINITE ? Long.MAX_VALUE : computeDurationHint();
        final Handler handler = new Handler(Looper.getMainLooper());
        final float[] shape = new float[7];
        show(view, 0, shape);
        handler.postDelayed(new Runnable() {
            private boolean told;
            private long rounds;

            public void run() {
                if (mine != run || ended) {
                    return;
                }
                long elapsed = android.os.SystemClock.uptimeMillis() - from;
                if (!told && elapsed >= startOffset) {
                    told = true;
                    if (listener != null) {
                        listener.onAnimationStart(Animation.this);
                    }
                    if (mine != run || ended) {
                        return;
                    }
                }
                if (elapsed >= total) {
                    ended = true;
                    if (fillAfter) {
                        show(view, total, shape);
                    } else if (view != null) {
                        Host.clearMotion(view);
                    }
                    if (!fillAfter) {
                        target = null;
                    }
                    if (listener != null) {
                        listener.onAnimationEnd(Animation.this);
                    }
                    return;
                }
                if (told && duration > 0 && listener != null) {
                    long now = (elapsed - startOffset) / duration;
                    if (now > rounds) {
                        rounds = now;
                        listener.onAnimationRepeat(Animation.this);
                        if (mine != run || ended) {
                            return;
                        }
                    }
                }
                show(view, elapsed, shape);
                // 보이지 않게 된 뷰(화면에서 뗀 것 등)의 끝없는 움직임도 박자는 계속 온다.
                handler.postDelayed(this, Math.max(1, Math.min(16, total - elapsed)));
            }
        }, Math.min(16, Math.max(0, startOffset)));
    }

    /** 지금의 모양을 셈해 뷰에 건다. */
    private void show(android.view.View view, long elapsed, float[] shape) {
        if (view == null) {
            return;
        }
        shape[0] = 1;
        shape[1] = 1;
        shape[2] = 0;
        shape[3] = 0;
        shape[4] = 1;
        shape[5] = 0;
        shape[6] = 0;
        int parentWidth = view.getWidth();
        int parentHeight = view.getHeight();
        if (view.getParent() instanceof android.view.View) {
            android.view.View parent = (android.view.View) view.getParent();
            parentWidth = parent.getWidth();
            parentHeight = parent.getHeight();
        }
        if (shapeAfter(elapsed, shape, view.getWidth(), view.getHeight(), parentWidth,
                parentHeight)) {
            Host.setMotion(view, shape);
        } else {
            Host.clearMotion(view);
        }
    }
}
