/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

/** 터치(메아리에서는 마우스) 한 번의 움직임. 좌표는 받는 뷰의 왼쪽 위가 (0, 0)이다. */
public final class MotionEvent {
    public static final int ACTION_DOWN = 0;
    public static final int ACTION_UP = 1;
    public static final int ACTION_MOVE = 2;
    public static final int ACTION_CANCEL = 3;
    public static final int ACTION_OUTSIDE = 4;
    public static final int ACTION_POINTER_DOWN = 5;
    public static final int ACTION_POINTER_UP = 6;
    public static final int ACTION_MASK = 0xff;

    private long downTime;
    private long eventTime;
    private int action;
    private float x;
    private float y;
    private float rawX;
    private float rawY;

    private MotionEvent() {
    }

    public static MotionEvent obtain(long downTime, long eventTime, int action, float x, float y,
            int metaState) {
        MotionEvent event = new MotionEvent();
        event.downTime = downTime;
        event.eventTime = eventTime;
        event.action = action;
        event.x = x;
        event.y = y;
        event.rawX = x;
        event.rawY = y;
        return event;
    }

    public static MotionEvent obtain(MotionEvent other) {
        MotionEvent event = obtain(other.downTime, other.eventTime, other.action, other.x,
                other.y, 0);
        event.rawX = other.rawX;
        event.rawY = other.rawY;
        return event;
    }

    /** 런타임이 부른다: 창 안의 좌표(raw)와 받는 뷰 안의 좌표를 함께 적는다. */
    static MotionEvent make(long downTime, long eventTime, int action, float x, float y,
            float rawX, float rawY) {
        MotionEvent event = obtain(downTime, eventTime, action, x, y, 0);
        event.rawX = rawX;
        event.rawY = rawY;
        return event;
    }

    public int getAction() {
        return action;
    }

    public int getActionMasked() {
        return action & ACTION_MASK;
    }

    public int getActionIndex() {
        return 0;
    }

    public void setAction(int action) {
        this.action = action;
    }

    public float getX() {
        return x;
    }

    public float getY() {
        return y;
    }

    public float getRawX() {
        return rawX;
    }

    public float getRawY() {
        return rawY;
    }

    /** 손가락은 항상 하나다 (마우스). */
    public int getPointerCount() {
        return 1;
    }

    public int getPointerId(int pointerIndex) {
        return 0;
    }

    public int findPointerIndex(int pointerId) {
        return pointerId == 0 ? 0 : -1;
    }

    public float getX(int pointerIndex) {
        return x;
    }

    public float getY(int pointerIndex) {
        return y;
    }

    public float getPressure() {
        return 1.0f;
    }

    public float getSize() {
        return 0.0f;
    }

    public long getDownTime() {
        return downTime;
    }

    public long getEventTime() {
        return eventTime;
    }

    public int getMetaState() {
        return 0;
    }

    public void setLocation(float x, float y) {
        this.x = x;
        this.y = y;
    }

    public void offsetLocation(float deltaX, float deltaY) {
        x += deltaX;
        y += deltaY;
    }

    public void recycle() {
    }

    @Override
    public String toString() {
        return "MotionEvent { action=" + action + ", x=" + x + ", y=" + y + " }";
    }
}
