/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

/**
 * 손가락이 움직이는 빠르기를 재는 것. 지나온 자리를 스무 개까지 기억하고, 마지막 0.1초 동안
 * 움직인 거리로 빠르기를 셈한다 (폰의 셈보다 거칠다). 손가락은 하나만 안다.
 */
public final class VelocityTracker {
    private static final int KEEP = 20;
    private static final long WINDOW = 100;

    private final float[] xs = new float[KEEP];
    private final float[] ys = new float[KEEP];
    private final long[] times = new long[KEEP];
    private int count;
    private float velocityX;
    private float velocityY;

    private VelocityTracker() {
    }

    public static VelocityTracker obtain() {
        return new VelocityTracker();
    }

    public void recycle() {
        clear();
    }

    public void clear() {
        count = 0;
        velocityX = 0;
        velocityY = 0;
    }

    public void addMovement(MotionEvent event) {
        if (event == null) {
            throw new IllegalArgumentException("event must not be null");
        }
        if (event.getAction() == MotionEvent.ACTION_DOWN) {
            count = 0;
        }
        if (count == KEEP) {
            System.arraycopy(xs, 1, xs, 0, KEEP - 1);
            System.arraycopy(ys, 1, ys, 0, KEEP - 1);
            System.arraycopy(times, 1, times, 0, KEEP - 1);
            count--;
        }
        xs[count] = event.getRawX();
        ys[count] = event.getRawY();
        times[count] = event.getEventTime();
        count++;
    }

    public void computeCurrentVelocity(int units) {
        computeCurrentVelocity(units, Float.MAX_VALUE);
    }

    /** units: 몇 밀리초 동안 가는 거리로 셀지 (1000이면 초당 픽셀). */
    public void computeCurrentVelocity(int units, float maxVelocity) {
        velocityX = 0;
        velocityY = 0;
        if (count < 2) {
            return;
        }
        int last = count - 1;
        int first = last;
        while (first > 0 && times[last] - times[first - 1] <= WINDOW) {
            first--;
        }
        long elapsed = times[last] - times[first];
        if (elapsed <= 0) {
            return;
        }
        velocityX = clamp((xs[last] - xs[first]) * units / elapsed, maxVelocity);
        velocityY = clamp((ys[last] - ys[first]) * units / elapsed, maxVelocity);
    }

    private static float clamp(float value, float max) {
        return Math.max(-max, Math.min(max, value));
    }

    public float getXVelocity() {
        return velocityX;
    }

    public float getYVelocity() {
        return velocityY;
    }

    public float getXVelocity(int id) {
        return velocityX;
    }

    public float getYVelocity(int id) {
        return velocityY;
    }
}
