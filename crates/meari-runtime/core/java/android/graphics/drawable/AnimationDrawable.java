/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable;

import android.os.Handler;
import android.os.Looper;
import java.util.ArrayList;

/** 그림 여러 장을 차례로 바꿔 가며 보여 주는 것. 장이 바뀔 때의 서서히 바뀜은 없다. */
public class AnimationDrawable extends DrawableContainer implements Animatable {
    private final class Frames extends DrawableContainerState {
        @Override
        public Drawable newDrawable() {
            return AnimationDrawable.this;
        }
    }

    private final Frames frames = new Frames();
    private final ArrayList<Integer> durations = new ArrayList<Integer>();
    private final Handler handler = new Handler(Looper.getMainLooper());
    private boolean oneShot;
    private boolean running;
    private int index = -1;

    private final Runnable next = new Runnable() {
        @Override
        public void run() {
            step();
        }
    };

    public AnimationDrawable() {
        setConstantState(frames);
    }

    public void addFrame(Drawable frame, int duration) {
        frames.addChild(frame);
        durations.add(duration);
        if (index < 0) {
            index = 0;
            selectDrawable(0);
        }
    }

    public int getNumberOfFrames() {
        return frames.getChildCount();
    }

    public Drawable getFrame(int at) {
        return frames.getChild(at);
    }

    public int getDuration(int at) {
        return durations.get(at);
    }

    public boolean isOneShot() {
        return oneShot;
    }

    public void setOneShot(boolean oneShot) {
        this.oneShot = oneShot;
    }

    @Override
    public void start() {
        if (running || frames.getChildCount() == 0) {
            return;
        }
        running = true;
        index = 0;
        selectDrawable(0);
        handler.postDelayed(next, Math.max(1, durations.get(0)));
    }

    @Override
    public void stop() {
        running = false;
        handler.removeCallbacks(next);
    }

    @Override
    public boolean isRunning() {
        return running;
    }

    private void step() {
        if (!running) {
            return;
        }
        int count = frames.getChildCount();
        if (index + 1 >= count) {
            if (oneShot) {
                running = false;
                return;
            }
            index = 0;
        } else {
            index++;
        }
        selectDrawable(index);
        handler.postDelayed(next, Math.max(1, durations.get(index)));
    }
}
