/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.animation;

import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.view.animation.AccelerateDecelerateInterpolator;
import java.util.ArrayList;

/**
 * 정해진 시간 동안 값을 바꿔 가며 알려 주는 것. 메인 스레드에서 16밀리초마다 한 박자씩 돈다
 * (런타임의 시계를 따른다).
 */
public class ValueAnimator extends Animator {
    public static final int RESTART = 1;
    public static final int REVERSE = 2;
    public static final int INFINITE = -1;

    public interface AnimatorUpdateListener {
        void onAnimationUpdate(ValueAnimator animation);
    }

    private static final long FRAME = 16;
    private static float durationScale = 1.0f;

    PropertyValuesHolder[] holders = new PropertyValuesHolder[0];
    private long duration = 300;
    private long startDelay;
    private int repeatCount;
    private int repeatMode = RESTART;
    private TimeInterpolator interpolator = new AccelerateDecelerateInterpolator();
    private ArrayList<AnimatorUpdateListener> updateListeners;

    private Handler handler;
    private boolean started;
    private boolean running;
    private boolean reversing;
    /** 첫 박자의 시각. 멈춰 둔 동안은 뒤로 밀린다. */
    private long startTime;
    private long pausedAt;
    private float fraction;
    /** 시작할 때마다 하나씩 는다: 지난 실행이 맡겨 둔 박자가 뒤늦게 와도 알아본다. */
    private int run;

    public ValueAnimator() {
    }

    public static ValueAnimator ofFloat(float... values) {
        ValueAnimator animator = new ValueAnimator();
        animator.setFloatValues(values);
        return animator;
    }

    public static ValueAnimator ofInt(int... values) {
        ValueAnimator animator = new ValueAnimator();
        animator.setIntValues(values);
        return animator;
    }

    public static ValueAnimator ofArgb(int... values) {
        ValueAnimator animator = new ValueAnimator();
        animator.setIntValues(values);
        animator.setEvaluator(ArgbEvaluator.getInstance());
        return animator;
    }

    public static ValueAnimator ofObject(TypeEvaluator evaluator, Object... values) {
        ValueAnimator animator = new ValueAnimator();
        animator.setObjectValues(values);
        animator.setEvaluator(evaluator);
        return animator;
    }

    public static ValueAnimator ofPropertyValuesHolder(PropertyValuesHolder... values) {
        ValueAnimator animator = new ValueAnimator();
        animator.setValues(values);
        return animator;
    }

    public void setFloatValues(float... values) {
        if (values == null || values.length == 0) {
            return;
        }
        if (holders.length == 0) {
            setValues(PropertyValuesHolder.ofFloat("", values));
        } else {
            holders[0].setFloatValues(values);
        }
    }

    public void setIntValues(int... values) {
        if (values == null || values.length == 0) {
            return;
        }
        if (holders.length == 0) {
            setValues(PropertyValuesHolder.ofInt("", values));
        } else {
            holders[0].setIntValues(values);
        }
    }

    public void setObjectValues(Object... values) {
        if (values == null || values.length == 0) {
            return;
        }
        if (holders.length == 0) {
            setValues(PropertyValuesHolder.ofObject("", null, values));
        } else {
            holders[0].setObjectValues(values);
        }
    }

    public void setValues(PropertyValuesHolder... values) {
        holders = values.clone();
    }

    public PropertyValuesHolder[] getValues() {
        return holders;
    }

    public void setEvaluator(TypeEvaluator value) {
        if (value != null && holders.length > 0) {
            holders[0].setEvaluator(value);
        }
    }

    public ValueAnimator setDuration(long duration) {
        if (duration < 0) {
            throw new IllegalArgumentException("Animators cannot have negative duration: "
                    + duration);
        }
        this.duration = duration;
        return this;
    }

    public long getDuration() {
        return duration;
    }

    public long getTotalDuration() {
        if (repeatCount == INFINITE) {
            return DURATION_INFINITE;
        }
        return startDelay + duration * (repeatCount + 1);
    }

    public long getStartDelay() {
        return startDelay;
    }

    public void setStartDelay(long startDelay) {
        this.startDelay = startDelay < 0 ? 0 : startDelay;
    }

    public void setRepeatCount(int value) {
        repeatCount = value;
    }

    public int getRepeatCount() {
        return repeatCount;
    }

    public void setRepeatMode(int value) {
        repeatMode = value;
    }

    public int getRepeatMode() {
        return repeatMode;
    }

    public void setInterpolator(TimeInterpolator value) {
        interpolator = value != null ? value : new android.view.animation.LinearInterpolator();
    }

    public TimeInterpolator getInterpolator() {
        return interpolator;
    }

    public void addUpdateListener(AnimatorUpdateListener listener) {
        if (updateListeners == null) {
            updateListeners = new ArrayList<AnimatorUpdateListener>();
        }
        updateListeners.add(listener);
    }

    public void removeUpdateListener(AnimatorUpdateListener listener) {
        if (updateListeners != null) {
            updateListeners.remove(listener);
        }
    }

    public void removeAllUpdateListeners() {
        updateListeners = null;
    }

    public static long getFrameDelay() {
        return FRAME;
    }

    public static void setFrameDelay(long frameDelay) {
    }

    public static boolean areAnimatorsEnabled() {
        return true;
    }

    public static float getDurationScale() {
        return durationScale;
    }

    public Object getAnimatedValue() {
        return holders.length > 0 ? holders[0].current : null;
    }

    public Object getAnimatedValue(String propertyName) {
        for (int i = 0; i < holders.length; i++) {
            if (propertyName.equals(holders[i].name)) {
                return holders[i].current;
            }
        }
        return null;
    }

    public float getAnimatedFraction() {
        return fraction;
    }

    public boolean isRunning() {
        return running;
    }

    public boolean isStarted() {
        return started;
    }

    public void start() {
        begin(false);
    }

    public void reverse() {
        begin(true);
    }

    private void begin(boolean backwards) {
        if (handler == null) {
            handler = new Handler(Looper.getMainLooper());
        }
        run++;
        reversing = backwards;
        started = true;
        running = false;
        paused = false;
        startTime = SystemClock.uptimeMillis() + startDelay;
        tell(0);
        if (!started) {
            return;
        }
        // 기다림이 없으면 첫 값은 바로 나온다 (폰과 같다).
        if (startDelay == 0) {
            running = true;
            apply(backwards ? 1.0f : 0.0f);
        }
        schedule(startDelay == 0 ? FRAME : startDelay);
    }

    private void schedule(long delay) {
        final int mine = run;
        handler.postDelayed(new Runnable() {
            public void run() {
                if (mine == run && started) {
                    frame();
                }
            }
        }, delay);
    }

    private void frame() {
        if (paused) {
            return;
        }
        long elapsed = SystemClock.uptimeMillis() - startTime;
        if (elapsed < 0) {
            schedule(-elapsed);
            return;
        }
        running = true;
        float position = duration <= 0 ? repeatCount + 1 : (float) elapsed / duration;
        boolean done = repeatCount != INFINITE && position >= repeatCount + 1;
        if (duration <= 0 && repeatCount == INFINITE) {
            done = true;
        }
        if (done) {
            boolean turned = repeatMode == REVERSE && (repeatCount % 2) == 1;
            apply((reversing != turned) ? 0.0f : 1.0f);
            finish();
            return;
        }
        int lap = (int) position;
        float within = position - lap;
        if (lap != lastLap) {
            lastLap = lap;
            tell(3);
            if (!started) {
                return;
            }
        }
        boolean turned = repeatMode == REVERSE && (lap % 2) == 1;
        apply((reversing != turned) ? 1.0f - within : within);
        if (started) {
            schedule(FRAME);
        }
    }

    private int lastLap;

    /** 지나온 비율(0~1)을 빠르기 곡선에 태워 값을 셈하고 알린다. */
    private void apply(float raw) {
        fraction = interpolator.getInterpolation(raw);
        for (int i = 0; i < holders.length; i++) {
            holders[i].calculate(fraction);
        }
        animateValue(fraction);
        if (updateListeners != null) {
            Object[] copy = updateListeners.toArray();
            for (int i = 0; i < copy.length; i++) {
                ((AnimatorUpdateListener) copy[i]).onAnimationUpdate(this);
            }
        }
    }

    /** 값이 새로 셈해질 때마다 불린다. ObjectAnimator가 여기서 대상에 값을 넣는다. */
    void animateValue(float fraction) {
    }

    private void finish() {
        started = false;
        running = false;
        paused = false;
        lastLap = 0;
        run++;
        tell(1);
    }

    public void cancel() {
        if (!started) {
            return;
        }
        tell(2);
        finish();
    }

    public void end() {
        if (!started) {
            // 시작한 적이 없으면 시작하고 바로 끝낸다.
            run++;
            started = true;
            tell(0);
        }
        boolean turned = repeatMode == REVERSE && repeatCount != INFINITE
                && (repeatCount % 2) == 1;
        apply((reversing != turned) ? 0.0f : 1.0f);
        finish();
    }

    public void pause() {
        boolean was = paused;
        super.pause();
        if (paused && !was) {
            pausedAt = SystemClock.uptimeMillis();
        }
    }

    public void resume() {
        boolean was = paused;
        super.resume();
        if (was && !paused && started) {
            startTime += SystemClock.uptimeMillis() - pausedAt;
            schedule(FRAME);
        }
    }

    public void setCurrentPlayTime(long playTime) {
        setCurrentFraction(duration > 0 ? (float) playTime / duration : 1.0f);
    }

    public void setCurrentFraction(float position) {
        startTime = SystemClock.uptimeMillis() - (long) (position * duration);
        float within = position - (float) Math.floor(position);
        if (position >= repeatCount + 1 && repeatCount != INFINITE) {
            within = 1.0f;
        }
        apply(reversing ? 1.0f - within : within);
    }

    public long getCurrentPlayTime() {
        if (!started) {
            return 0;
        }
        long elapsed = SystemClock.uptimeMillis() - startTime;
        return elapsed < 0 ? 0 : elapsed;
    }

    public ValueAnimator clone() {
        ValueAnimator copy = (ValueAnimator) super.clone();
        if (updateListeners != null) {
            copy.updateListeners = new ArrayList<AnimatorUpdateListener>(updateListeners);
        }
        copy.holders = new PropertyValuesHolder[holders.length];
        for (int i = 0; i < holders.length; i++) {
            copy.holders[i] = holders[i].clone();
        }
        copy.started = false;
        copy.running = false;
        copy.paused = false;
        copy.handler = null;
        return copy;
    }
}
