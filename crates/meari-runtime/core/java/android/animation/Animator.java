/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.animation;

import java.util.ArrayList;

/** 시간에 따라 값을 바꿔 가는 것의 바탕. */
public abstract class Animator implements Cloneable {
    public static final long DURATION_INFINITE = -1;

    public interface AnimatorListener {
        void onAnimationStart(Animator animation);

        void onAnimationEnd(Animator animation);

        void onAnimationCancel(Animator animation);

        void onAnimationRepeat(Animator animation);
    }

    public interface AnimatorPauseListener {
        void onAnimationPause(Animator animation);

        void onAnimationResume(Animator animation);
    }

    ArrayList<AnimatorListener> listeners;
    ArrayList<AnimatorPauseListener> pauseListeners;
    boolean paused;

    public void start() {
    }

    public void cancel() {
    }

    public void end() {
    }

    public void pause() {
        if (isStarted() && !paused) {
            paused = true;
            if (pauseListeners != null) {
                Object[] copy = pauseListeners.toArray();
                for (int i = 0; i < copy.length; i++) {
                    ((AnimatorPauseListener) copy[i]).onAnimationPause(this);
                }
            }
        }
    }

    public void resume() {
        if (paused) {
            paused = false;
            if (pauseListeners != null) {
                Object[] copy = pauseListeners.toArray();
                for (int i = 0; i < copy.length; i++) {
                    ((AnimatorPauseListener) copy[i]).onAnimationResume(this);
                }
            }
        }
    }

    public boolean isPaused() {
        return paused;
    }

    public abstract long getStartDelay();

    public abstract void setStartDelay(long startDelay);

    public abstract Animator setDuration(long duration);

    public abstract long getDuration();

    public long getTotalDuration() {
        long duration = getDuration();
        return duration == DURATION_INFINITE ? DURATION_INFINITE : getStartDelay() + duration;
    }

    public abstract void setInterpolator(TimeInterpolator value);

    public TimeInterpolator getInterpolator() {
        return null;
    }

    public abstract boolean isRunning();

    public boolean isStarted() {
        return isRunning();
    }

    public void addListener(AnimatorListener listener) {
        if (listeners == null) {
            listeners = new ArrayList<AnimatorListener>();
        }
        listeners.add(listener);
    }

    public void removeListener(AnimatorListener listener) {
        if (listeners != null) {
            listeners.remove(listener);
            if (listeners.isEmpty()) {
                listeners = null;
            }
        }
    }

    public ArrayList<AnimatorListener> getListeners() {
        return listeners;
    }

    public void addPauseListener(AnimatorPauseListener listener) {
        if (pauseListeners == null) {
            pauseListeners = new ArrayList<AnimatorPauseListener>();
        }
        pauseListeners.add(listener);
    }

    public void removePauseListener(AnimatorPauseListener listener) {
        if (pauseListeners != null) {
            pauseListeners.remove(listener);
        }
    }

    public void removeAllListeners() {
        listeners = null;
        pauseListeners = null;
    }

    public void setTarget(Object target) {
    }

    public void setupStartValues() {
    }

    public void setupEndValues() {
    }

    public Animator clone() {
        try {
            Animator copy = (Animator) super.clone();
            if (listeners != null) {
                copy.listeners = new ArrayList<AnimatorListener>(listeners);
            }
            if (pauseListeners != null) {
                copy.pauseListeners = new ArrayList<AnimatorPauseListener>(pauseListeners);
            }
            return copy;
        } catch (CloneNotSupportedException e) {
            throw new AssertionError();
        }
    }

    /** 듣는 이들에게 알린다: 0 시작, 1 끝, 2 그만둠, 3 되풀이. 부르는 동안 목록이 바뀌어도 된다. */
    void tell(int what) {
        if (listeners == null) {
            return;
        }
        Object[] copy = listeners.toArray();
        for (int i = 0; i < copy.length; i++) {
            AnimatorListener listener = (AnimatorListener) copy[i];
            if (what == 0) {
                listener.onAnimationStart(this);
            } else if (what == 1) {
                listener.onAnimationEnd(this);
            } else if (what == 2) {
                listener.onAnimationCancel(this);
            } else {
                listener.onAnimationRepeat(this);
            }
        }
    }
}
