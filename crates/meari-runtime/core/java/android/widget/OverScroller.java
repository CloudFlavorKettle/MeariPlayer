/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.os.SystemClock;

/**
 * 밀기와 튕기기의 자리를 시간에 따라 셈하는 것. 앱의 뷰가 한 박자마다 computeScrollOffset()을
 * 불러 지금 자리를 읽는다. 끝을 넘어 늘어났다 돌아오는 움직임은 없다: 끝에서 멈춘다.
 */
public class OverScroller {
    private static final int DEFAULT_DURATION = 250;
    /** 튕긴 뒤 1초에 줄어드는 빠르기 (점/초²). */
    private static final float DECELERATION = 2000.0f;

    private int startX;
    private int startY;
    private int finalX;
    private int finalY;
    private int currX;
    private int currY;
    private long startTime;
    private int duration;
    private boolean finished = true;
    /** 튕기기인가 (처음이 빠르고 차츰 느려진다). 아니면 밀기다. */
    private boolean flinging;
    private float velocity;
    private final android.view.animation.Interpolator interpolator;

    public OverScroller(android.content.Context context) {
        this(context, null);
    }

    public OverScroller(android.content.Context context,
            android.view.animation.Interpolator interpolator) {
        this.interpolator = interpolator;
    }

    public OverScroller(android.content.Context context,
            android.view.animation.Interpolator interpolator, float bounceCoefficientX,
            float bounceCoefficientY) {
        this(context, interpolator);
    }

    public OverScroller(android.content.Context context,
            android.view.animation.Interpolator interpolator, float bounceCoefficientX,
            float bounceCoefficientY, boolean flywheel) {
        this(context, interpolator);
    }

    public final void setFriction(float friction) {
    }

    public final boolean isFinished() {
        return finished;
    }

    public final void forceFinished(boolean finished) {
        this.finished = finished;
    }

    public final int getCurrX() {
        return currX;
    }

    public final int getCurrY() {
        return currY;
    }

    public float getCurrVelocity() {
        if (finished || !flinging || duration <= 0) {
            return 0f;
        }
        float passed = (SystemClock.uptimeMillis() - startTime) / (float) duration;
        return velocity * Math.max(0f, 1f - passed);
    }

    public final int getStartX() {
        return startX;
    }

    public final int getStartY() {
        return startY;
    }

    public final int getFinalX() {
        return finalX;
    }

    public final int getFinalY() {
        return finalY;
    }

    public final int getDuration() {
        return duration;
    }

    public int timePassed() {
        return (int) (SystemClock.uptimeMillis() - startTime);
    }

    /** 지금 자리를 셈한다. 아직 움직이는 중이면 true. */
    public boolean computeScrollOffset() {
        if (finished) {
            return false;
        }
        long passed = SystemClock.uptimeMillis() - startTime;
        if (passed >= duration) {
            currX = finalX;
            currY = finalY;
            finished = true;
            // 폰에서처럼 마지막 자리를 읽게 이번까지는 true다.
            return true;
        }
        float t = duration <= 0 ? 1f : passed / (float) duration;
        float along;
        if (flinging) {
            // 고르게 느려지는 움직임: 지나온 길은 t(2 - t)에 비례한다.
            along = t * (2f - t);
        } else if (interpolator != null) {
            along = interpolator.getInterpolation(t);
        } else {
            // 처음이 빠르고 끝이 느린 곡선.
            float inverse = 1f - t;
            along = 1f - inverse * inverse * inverse;
        }
        currX = startX + Math.round(along * (finalX - startX));
        currY = startY + Math.round(along * (finalY - startY));
        return true;
    }

    public void startScroll(int startX, int startY, int dx, int dy) {
        startScroll(startX, startY, dx, dy, DEFAULT_DURATION);
    }

    public void startScroll(int startX, int startY, int dx, int dy, int duration) {
        flinging = false;
        finished = false;
        this.duration = Math.max(0, duration);
        startTime = SystemClock.uptimeMillis();
        this.startX = startX;
        this.startY = startY;
        currX = startX;
        currY = startY;
        finalX = startX + dx;
        finalY = startY + dy;
    }

    public boolean springBack(int startX, int startY, int minX, int maxX, int minY, int maxY) {
        int x = Math.max(minX, Math.min(maxX, startX));
        int y = Math.max(minY, Math.min(maxY, startY));
        if (x == startX && y == startY) {
            finished = true;
            return false;
        }
        startScroll(startX, startY, x - startX, y - startY);
        return true;
    }

    public void fling(int startX, int startY, int velocityX, int velocityY, int minX, int maxX,
            int minY, int maxY) {
        fling(startX, startY, velocityX, velocityY, minX, maxX, minY, maxY, 0, 0);
    }

    public void fling(int startX, int startY, int velocityX, int velocityY, int minX, int maxX,
            int minY, int maxY, int overX, int overY) {
        flinging = true;
        finished = false;
        velocity = (float) Math.hypot(velocityX, velocityY);
        // 고르게 느려져 멈출 때까지: 시간 = 빠르기 / 줄어드는 빠르기, 길 = 빠르기 × 시간 / 2.
        float seconds = velocity / DECELERATION;
        duration = (int) (seconds * 1000f);
        startTime = SystemClock.uptimeMillis();
        this.startX = startX;
        this.startY = startY;
        currX = startX;
        currY = startY;
        finalX = Math.max(minX, Math.min(maxX, startX + Math.round(velocityX * seconds / 2f)));
        finalY = Math.max(minY, Math.min(maxY, startY + Math.round(velocityY * seconds / 2f)));
        if (duration <= 0) {
            finished = true;
            currX = finalX;
            currY = finalY;
        }
    }

    public void notifyHorizontalEdgeReached(int startX, int finalX, int overX) {
    }

    public void notifyVerticalEdgeReached(int startY, int finalY, int overY) {
    }

    public boolean isOverScrolled() {
        return false;
    }

    public void abortAnimation() {
        currX = finalX;
        currY = finalY;
        finished = true;
    }

    public void extendDuration(int extend) {
        duration = timePassed() + extend;
        finished = false;
    }

    public void setFinalX(int newX) {
        finalX = newX;
        finished = false;
    }

    public void setFinalY(int newY) {
        finalY = newY;
        finished = false;
    }
}
