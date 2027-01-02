/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.animation.Animator;
import android.animation.TimeInterpolator;
import android.animation.ValueAnimator;

/** view.animate()가 주는 것: 뷰의 값 몇 개를 지금 값에서 정한 값으로 옮겨 간다. */
public class ViewPropertyAnimator {
    private static final int COUNT = 8;

    private final View view;
    private final boolean[] wanted = new boolean[COUNT];
    private final float[] to = new float[COUNT];
    private final float[] from = new float[COUNT];
    private long duration = 300;
    private long startDelay;
    private TimeInterpolator interpolator;
    private Animator.AnimatorListener listener;
    private ValueAnimator.AnimatorUpdateListener updateListener;
    private Runnable startAction;
    private Runnable endAction;
    private ValueAnimator running;
    private boolean pending;

    ViewPropertyAnimator(View view) {
        this.view = view;
    }

    /** 런타임이 부른다 (View.animate). */
    public static ViewPropertyAnimator of(View view) {
        return new ViewPropertyAnimator(view);
    }

    private float now(int which) {
        switch (which) {
            case 0: return view.getAlpha();
            case 1: return view.getTranslationX();
            case 2: return view.getTranslationY();
            case 3: return view.getScaleX();
            case 4: return view.getScaleY();
            case 5: return view.getRotation();
            case 6: return view.getX();
            default: return view.getY();
        }
    }

    private void put(int which, float value) {
        switch (which) {
            case 0: view.setAlpha(value); break;
            case 1: view.setTranslationX(value); break;
            case 2: view.setTranslationY(value); break;
            case 3: view.setScaleX(value); break;
            case 4: view.setScaleY(value); break;
            case 5: view.setRotation(value); break;
            case 6: view.setX(value); break;
            default: view.setY(value); break;
        }
    }

    private ViewPropertyAnimator want(int which, float value, boolean relative) {
        wanted[which] = true;
        to[which] = relative ? now(which) + value : value;
        // 폰에서처럼 따로 start()를 부르지 않아도 다음 차례에 시작한다.
        if (!pending) {
            pending = true;
            view.post(new Runnable() {
                public void run() {
                    if (pending) {
                        start();
                    }
                }
            });
        }
        return this;
    }

    public ViewPropertyAnimator alpha(float value) {
        return want(0, value, false);
    }

    public ViewPropertyAnimator alphaBy(float value) {
        return want(0, value, true);
    }

    public ViewPropertyAnimator translationX(float value) {
        return want(1, value, false);
    }

    public ViewPropertyAnimator translationXBy(float value) {
        return want(1, value, true);
    }

    public ViewPropertyAnimator translationY(float value) {
        return want(2, value, false);
    }

    public ViewPropertyAnimator translationYBy(float value) {
        return want(2, value, true);
    }

    public ViewPropertyAnimator scaleX(float value) {
        return want(3, value, false);
    }

    public ViewPropertyAnimator scaleXBy(float value) {
        return want(3, value, true);
    }

    public ViewPropertyAnimator scaleY(float value) {
        return want(4, value, false);
    }

    public ViewPropertyAnimator scaleYBy(float value) {
        return want(4, value, true);
    }

    public ViewPropertyAnimator rotation(float value) {
        return want(5, value, false);
    }

    public ViewPropertyAnimator rotationBy(float value) {
        return want(5, value, true);
    }

    public ViewPropertyAnimator x(float value) {
        return want(6, value, false);
    }

    public ViewPropertyAnimator xBy(float value) {
        return want(6, value, true);
    }

    public ViewPropertyAnimator y(float value) {
        return want(7, value, false);
    }

    public ViewPropertyAnimator yBy(float value) {
        return want(7, value, true);
    }

    /** 깊이 방향과 옆으로 돌리기는 메아리에 없다: 받기만 한다. */
    public ViewPropertyAnimator translationZ(float value) {
        return this;
    }

    public ViewPropertyAnimator rotationX(float value) {
        return this;
    }

    public ViewPropertyAnimator rotationY(float value) {
        return this;
    }

    public ViewPropertyAnimator setDuration(long duration) {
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

    public ViewPropertyAnimator setStartDelay(long startDelay) {
        this.startDelay = startDelay < 0 ? 0 : startDelay;
        return this;
    }

    public long getStartDelay() {
        return startDelay;
    }

    public ViewPropertyAnimator setInterpolator(TimeInterpolator interpolator) {
        this.interpolator = interpolator;
        return this;
    }

    public TimeInterpolator getInterpolator() {
        return interpolator;
    }

    public ViewPropertyAnimator setListener(Animator.AnimatorListener listener) {
        this.listener = listener;
        return this;
    }

    public ViewPropertyAnimator setUpdateListener(
            ValueAnimator.AnimatorUpdateListener listener) {
        this.updateListener = listener;
        return this;
    }

    public ViewPropertyAnimator withStartAction(Runnable runnable) {
        startAction = runnable;
        return this;
    }

    public ViewPropertyAnimator withEndAction(Runnable runnable) {
        endAction = runnable;
        return this;
    }

    public ViewPropertyAnimator withLayer() {
        return this;
    }

    public void start() {
        pending = false;
        if (running != null) {
            running.cancel();
        }
        final boolean[] moving = wanted.clone();
        final float[] target = to.clone();
        for (int i = 0; i < COUNT; i++) {
            from[i] = now(i);
            wanted[i] = false;
        }
        final float[] origin = from.clone();
        final ValueAnimator animator = ValueAnimator.ofFloat(0f, 1f);
        animator.setDuration(duration);
        animator.setStartDelay(startDelay);
        if (interpolator != null) {
            animator.setInterpolator(interpolator);
        }
        animator.addUpdateListener(new ValueAnimator.AnimatorUpdateListener() {
            public void onAnimationUpdate(ValueAnimator animation) {
                float fraction = animation.getAnimatedFraction();
                for (int i = 0; i < COUNT; i++) {
                    if (moving[i]) {
                        put(i, origin[i] + fraction * (target[i] - origin[i]));
                    }
                }
                if (updateListener != null) {
                    updateListener.onAnimationUpdate(animation);
                }
            }
        });
        final Runnable atStart = startAction;
        final Runnable atEnd = endAction;
        startAction = null;
        endAction = null;
        final Animator.AnimatorListener told = listener;
        animator.addListener(new Animator.AnimatorListener() {
            private boolean cancelled;

            public void onAnimationStart(Animator animation) {
                if (atStart != null) {
                    atStart.run();
                }
                if (told != null) {
                    told.onAnimationStart(animation);
                }
            }

            public void onAnimationEnd(Animator animation) {
                if (running == animator) {
                    running = null;
                }
                if (told != null) {
                    told.onAnimationEnd(animation);
                }
                // 그만둔 움직임의 끝 일은 하지 않는다 (폰과 같다).
                if (atEnd != null && !cancelled) {
                    atEnd.run();
                }
            }

            public void onAnimationCancel(Animator animation) {
                cancelled = true;
                if (told != null) {
                    told.onAnimationCancel(animation);
                }
            }

            public void onAnimationRepeat(Animator animation) {
                if (told != null) {
                    told.onAnimationRepeat(animation);
                }
            }
        });
        running = animator;
        animator.start();
    }

    public void cancel() {
        pending = false;
        for (int i = 0; i < COUNT; i++) {
            wanted[i] = false;
        }
        if (running != null) {
            running.cancel();
        }
    }
}
