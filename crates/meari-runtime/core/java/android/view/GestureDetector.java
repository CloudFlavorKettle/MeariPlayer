/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.content.Context;
import android.os.Handler;

/**
 * 터치들을 보고 몸짓(톡 치기, 두 번 치기, 길게 누르기, 밀기, 튕기기)을 알아내 알려 주는 것.
 * 폰과 다른 점: 튕기는 빠르기는 마지막 두 터치 사이의 빠르기로 어림한다.
 */
public class GestureDetector {
    /** 몸짓을 듣는 것. */
    public interface OnGestureListener {
        boolean onDown(MotionEvent e);

        void onShowPress(MotionEvent e);

        boolean onSingleTapUp(MotionEvent e);

        boolean onScroll(MotionEvent e1, MotionEvent e2, float distanceX, float distanceY);

        void onLongPress(MotionEvent e);

        boolean onFling(MotionEvent e1, MotionEvent e2, float velocityX, float velocityY);
    }

    /** 두 번 치기를 듣는 것. */
    public interface OnDoubleTapListener {
        boolean onSingleTapConfirmed(MotionEvent e);

        boolean onDoubleTap(MotionEvent e);

        boolean onDoubleTapEvent(MotionEvent e);
    }

    /** 누른 채로 하는 몸짓을 듣는 것. 메아리는 부르지 않는다. */
    public interface OnContextClickListener {
        boolean onContextClick(MotionEvent e);
    }

    /** 필요한 것만 골라 재정의하라고 모두 비워 둔 것. */
    public static class SimpleOnGestureListener
            implements OnGestureListener, OnDoubleTapListener, OnContextClickListener {
        public boolean onSingleTapUp(MotionEvent e) {
            return false;
        }

        public void onLongPress(MotionEvent e) {
        }

        public boolean onScroll(MotionEvent e1, MotionEvent e2, float distanceX,
                float distanceY) {
            return false;
        }

        public boolean onFling(MotionEvent e1, MotionEvent e2, float velocityX,
                float velocityY) {
            return false;
        }

        public void onShowPress(MotionEvent e) {
        }

        public boolean onDown(MotionEvent e) {
            return false;
        }

        public boolean onDoubleTap(MotionEvent e) {
            return false;
        }

        public boolean onDoubleTapEvent(MotionEvent e) {
            return false;
        }

        public boolean onSingleTapConfirmed(MotionEvent e) {
            return false;
        }

        public boolean onContextClick(MotionEvent e) {
            return false;
        }
    }

    /** 이만큼(픽셀) 넘게 움직이면 톡 친 것이 아니라 민 것이다. */
    private static final int TOUCH_SLOP = 8;
    /** 두 번째 톡이 첫 번째에서 이만큼 안에 있어야 두 번 치기다. */
    private static final int DOUBLE_TAP_SLOP = 100;
    private static final int DOUBLE_TAP_TIMEOUT = 300;
    private static final int LONG_PRESS_TIMEOUT = 500;
    /** 이보다 빠르게(픽셀/초) 떼야 튕긴 것이다. */
    private static final float MIN_FLING_VELOCITY = 50;

    private final OnGestureListener listener;
    private OnDoubleTapListener doubleTapListener;
    private final Handler handler;
    private boolean longpressEnabled = true;

    private MotionEvent down;
    private MotionEvent previousUp;
    private boolean inTapRegion;
    private boolean inLongPress;
    private boolean doubleTapping;
    private boolean stillDown;
    private boolean deferConfirm;
    private float lastX;
    private float lastY;
    private float beforeX;
    private float beforeY;
    private long lastTime;
    private long beforeTime;
    /** "한 번만 쳤다"고 알릴 일이 기다리는 중인가. */
    private boolean confirmPending;

    private final Runnable longPress = new Runnable() {
        @Override
        public void run() {
            inLongPress = true;
            listener.onLongPress(down);
        }
    };

    private final Runnable confirmTap = new Runnable() {
        @Override
        public void run() {
            confirmPending = false;
            if (doubleTapListener == null) {
                return;
            }
            if (stillDown) {
                deferConfirm = true;
            } else {
                doubleTapListener.onSingleTapConfirmed(down);
            }
        }
    };

    public GestureDetector(Context context, OnGestureListener listener) {
        this(context, listener, null);
    }

    public GestureDetector(OnGestureListener listener) {
        this(null, listener, null);
    }

    public GestureDetector(Context context, OnGestureListener listener, Handler handler) {
        if (listener == null) {
            throw new NullPointerException("OnGestureListener must not be null");
        }
        this.listener = listener;
        this.handler = handler != null ? handler : new Handler();
        if (listener instanceof OnDoubleTapListener) {
            doubleTapListener = (OnDoubleTapListener) listener;
        }
    }

    public GestureDetector(Context context, OnGestureListener listener, Handler handler,
            boolean unused) {
        this(context, listener, handler);
    }

    public void setOnDoubleTapListener(OnDoubleTapListener onDoubleTapListener) {
        doubleTapListener = onDoubleTapListener;
    }

    public void setContextClickListener(OnContextClickListener onContextClickListener) {
    }

    public void setIsLongpressEnabled(boolean isLongpressEnabled) {
        longpressEnabled = isLongpressEnabled;
    }

    public boolean isLongpressEnabled() {
        return longpressEnabled;
    }

    public boolean onGenericMotionEvent(MotionEvent ev) {
        return false;
    }

    public boolean onTouchEvent(MotionEvent ev) {
        float x = ev.getX();
        float y = ev.getY();
        boolean handled = false;
        switch (ev.getAction() & MotionEvent.ACTION_MASK) {
            case MotionEvent.ACTION_DOWN:
                if (doubleTapListener != null) {
                    boolean waiting = confirmPending;
                    dropConfirm();
                    if (down != null && previousUp != null && waiting
                            && isDoubleTap(down, previousUp, ev)) {
                        doubleTapping = true;
                        handled |= doubleTapListener.onDoubleTap(down);
                        handled |= doubleTapListener.onDoubleTapEvent(ev);
                    } else {
                        confirmPending = true;
                        handler.postDelayed(confirmTap, DOUBLE_TAP_TIMEOUT);
                    }
                }
                lastX = x;
                lastY = y;
                beforeX = x;
                beforeY = y;
                lastTime = ev.getEventTime();
                beforeTime = lastTime;
                down = MotionEvent.obtain(ev);
                inTapRegion = true;
                stillDown = true;
                inLongPress = false;
                deferConfirm = false;
                if (longpressEnabled) {
                    handler.removeCallbacks(longPress);
                    handler.postDelayed(longPress, LONG_PRESS_TIMEOUT);
                }
                handled |= listener.onDown(ev);
                break;
            case MotionEvent.ACTION_MOVE:
                if (inLongPress || down == null) {
                    break;
                }
                float scrollX = lastX - x;
                float scrollY = lastY - y;
                if (doubleTapping) {
                    handled |= doubleTapListener.onDoubleTapEvent(ev);
                } else if (inTapRegion) {
                    float dx = x - down.getX();
                    float dy = y - down.getY();
                    if (dx * dx + dy * dy > TOUCH_SLOP * TOUCH_SLOP) {
                        handled = listener.onScroll(down, ev, scrollX, scrollY);
                        moved(x, y, ev.getEventTime());
                        inTapRegion = false;
                        dropConfirm();
                        handler.removeCallbacks(longPress);
                    }
                } else if (Math.abs(scrollX) >= 1 || Math.abs(scrollY) >= 1) {
                    handled = listener.onScroll(down, ev, scrollX, scrollY);
                    moved(x, y, ev.getEventTime());
                }
                break;
            case MotionEvent.ACTION_UP:
                stillDown = false;
                if (down == null) {
                    break;
                }
                if (doubleTapping) {
                    handled |= doubleTapListener.onDoubleTapEvent(ev);
                } else if (inLongPress) {
                    dropConfirm();
                    inLongPress = false;
                } else if (inTapRegion) {
                    handled = listener.onSingleTapUp(ev);
                    if (deferConfirm && doubleTapListener != null) {
                        doubleTapListener.onSingleTapConfirmed(ev);
                    }
                } else {
                    // 떼기 직전의 빠르기(픽셀/초).
                    long span = Math.max(1, ev.getEventTime() - beforeTime);
                    float vx = (x - beforeX) * 1000f / span;
                    float vy = (y - beforeY) * 1000f / span;
                    if (Math.abs(vx) > MIN_FLING_VELOCITY || Math.abs(vy) > MIN_FLING_VELOCITY) {
                        handled = listener.onFling(down, ev, vx, vy);
                    }
                }
                previousUp = MotionEvent.obtain(ev);
                doubleTapping = false;
                deferConfirm = false;
                handler.removeCallbacks(longPress);
                break;
            case MotionEvent.ACTION_CANCEL:
                handler.removeCallbacks(longPress);
                dropConfirm();
                stillDown = false;
                doubleTapping = false;
                inTapRegion = false;
                inLongPress = false;
                deferConfirm = false;
                break;
            default:
                break;
        }
        return handled;
    }

    private void dropConfirm() {
        confirmPending = false;
        handler.removeCallbacks(confirmTap);
    }

    private void moved(float x, float y, long time) {
        beforeX = lastX;
        beforeY = lastY;
        beforeTime = lastTime;
        lastX = x;
        lastY = y;
        lastTime = time;
    }

    private boolean isDoubleTap(MotionEvent firstDown, MotionEvent firstUp,
            MotionEvent secondDown) {
        if (secondDown.getEventTime() - firstUp.getEventTime() > DOUBLE_TAP_TIMEOUT) {
            return false;
        }
        float dx = firstDown.getX() - secondDown.getX();
        float dy = firstDown.getY() - secondDown.getY();
        return dx * dx + dy * dy < DOUBLE_TAP_SLOP * DOUBLE_TAP_SLOP;
    }
}
