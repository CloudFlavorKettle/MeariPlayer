/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

import dev.meari.android.Host;

/**
 * main 스레드에 일을 맡기는 창구. 어느 스레드에서든 쪽지나 할 일(Runnable)을 보내면
 * main 스레드가 차례대로 처리한다.
 */
public class Handler {
    /** handleMessage를 재정의하지 않고 쪽지를 받는 방법. true를 돌려주면 거기서 끝난다. */
    public interface Callback {
        boolean handleMessage(Message msg);
    }

    private final Looper looper;
    private final Callback callback;

    public Handler() {
        this(Looper.myLooper(), null);
    }

    public Handler(Callback callback) {
        this(Looper.myLooper(), callback);
    }

    public Handler(Looper looper) {
        this(looper, null);
    }

    public Handler(Looper looper, Callback callback) {
        if (looper == null) {
            throw new RuntimeException(
                    "Can't create handler inside thread that has not called Looper.prepare()");
        }
        this.looper = looper;
        this.callback = callback;
    }

    /** 쪽지를 받았을 때 불린다. 앱이 재정의한다. */
    public void handleMessage(Message msg) {
    }

    /** 런타임이 부른다: 차례가 된 쪽지 하나를 처리한다. */
    public void dispatchMessage(Message msg) {
        if (msg.callback != null) {
            msg.callback.run();
            return;
        }
        if (callback != null && callback.handleMessage(msg)) {
            return;
        }
        handleMessage(msg);
    }

    public final Looper getLooper() {
        return looper;
    }

    public final Message obtainMessage() {
        return Message.obtain(this);
    }

    public final Message obtainMessage(int what) {
        return Message.obtain(this, what);
    }

    public final Message obtainMessage(int what, Object obj) {
        return Message.obtain(this, what, obj);
    }

    public final Message obtainMessage(int what, int arg1, int arg2) {
        return Message.obtain(this, what, arg1, arg2);
    }

    public final Message obtainMessage(int what, int arg1, int arg2, Object obj) {
        return Message.obtain(this, what, arg1, arg2, obj);
    }

    public final boolean post(Runnable r) {
        return sendMessageDelayed(Message.obtain(this, r), 0);
    }

    public final boolean postDelayed(Runnable r, long delayMillis) {
        return sendMessageDelayed(Message.obtain(this, r), delayMillis);
    }

    public final boolean postDelayed(Runnable r, Object token, long delayMillis) {
        return postAtTime(r, token, android.os.SystemClock.uptimeMillis() + delayMillis);
    }

    public final boolean postAtTime(Runnable r, long uptimeMillis) {
        return sendMessageAtTime(Message.obtain(this, r), uptimeMillis);
    }

    public final boolean postAtTime(Runnable r, Object token, long uptimeMillis) {
        Message message = Message.obtain(this, r);
        message.obj = token;
        return sendMessageAtTime(message, uptimeMillis);
    }

    public final boolean postAtFrontOfQueue(Runnable r) {
        return sendMessageAtTime(Message.obtain(this, r), 0);
    }

    public final boolean sendMessage(Message msg) {
        return sendMessageDelayed(msg, 0);
    }

    public final boolean sendEmptyMessage(int what) {
        return sendMessageDelayed(Message.obtain(this, what), 0);
    }

    public final boolean sendEmptyMessageDelayed(int what, long delayMillis) {
        return sendMessageDelayed(Message.obtain(this, what), delayMillis);
    }

    public final boolean sendEmptyMessageAtTime(int what, long uptimeMillis) {
        return sendMessageAtTime(Message.obtain(this, what), uptimeMillis);
    }

    public final boolean sendMessageDelayed(Message msg, long delayMillis) {
        if (delayMillis < 0) {
            delayMillis = 0;
        }
        return sendMessageAtTime(msg, Host.uptimeMillis() + delayMillis);
    }

    public final boolean sendMessageAtFrontOfQueue(Message msg) {
        return sendMessageAtTime(msg, 0);
    }

    public boolean sendMessageAtTime(Message msg, long uptimeMillis) {
        msg.target = this;
        msg.when = uptimeMillis;
        if (looper == Looper.getMainLooper()) {
            Host.enqueue(msg, uptimeMillis);
        } else {
            // 다른 스레드의 줄: 그 스레드가 꺼내 처리한다.
            looper.enqueue(msg);
        }
        return true;
    }

    private void remove(int what, Object token, Runnable callback, int how) {
        if (looper == Looper.getMainLooper()) {
            Host.removeMessages(this, what, token, callback, how);
        } else {
            looper.remove(this, what, token, callback, how);
        }
    }

    public final void removeCallbacks(Runnable r) {
        remove(0, null, r, 1);
    }

    public final void removeCallbacks(Runnable r, Object token) {
        remove(0, token, r, 1);
    }

    public final void removeMessages(int what) {
        remove(what, null, null, 0);
    }

    public final void removeMessages(int what, Object object) {
        remove(what, object, null, 0);
    }

    /** token이 null이면 이 Handler의 것을 모두 지운다. */
    public final void removeCallbacksAndMessages(Object token) {
        remove(0, token, null, 2);
    }

    public final boolean hasMessages(int what) {
        return looper == Looper.getMainLooper() ? Host.hasMessages(this, what) : looper.has(this, what);
    }

    public static Handler createAsync(Looper looper) {
        return new Handler(looper);
    }

    public static Handler createAsync(Looper looper, Callback callback) {
        return new Handler(looper, callback);
    }
}
