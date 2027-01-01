/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/** Handler에게 보내는 쪽지. */
public final class Message {
    public int what;
    public int arg1;
    public int arg2;
    public Object obj;
    Bundle data;
    Handler target;
    Runnable callback;
    long when;

    public Message() {
    }

    public static Message obtain() {
        return new Message();
    }

    public static Message obtain(Message original) {
        Message message = new Message();
        message.copyFrom(original);
        message.target = original.target;
        message.callback = original.callback;
        return message;
    }

    public static Message obtain(Handler handler) {
        Message message = new Message();
        message.target = handler;
        return message;
    }

    public static Message obtain(Handler handler, Runnable callback) {
        Message message = obtain(handler);
        message.callback = callback;
        return message;
    }

    public static Message obtain(Handler handler, int what) {
        Message message = obtain(handler);
        message.what = what;
        return message;
    }

    public static Message obtain(Handler handler, int what, Object obj) {
        Message message = obtain(handler, what);
        message.obj = obj;
        return message;
    }

    public static Message obtain(Handler handler, int what, int arg1, int arg2) {
        Message message = obtain(handler, what);
        message.arg1 = arg1;
        message.arg2 = arg2;
        return message;
    }

    public static Message obtain(Handler handler, int what, int arg1, int arg2, Object obj) {
        Message message = obtain(handler, what, arg1, arg2);
        message.obj = obj;
        return message;
    }

    public void copyFrom(Message other) {
        what = other.what;
        arg1 = other.arg1;
        arg2 = other.arg2;
        obj = other.obj;
        data = other.data == null ? null : new Bundle(other.data);
    }

    public Bundle getData() {
        if (data == null) {
            data = new Bundle();
        }
        return data;
    }

    public Bundle peekData() {
        return data;
    }

    public void setData(Bundle data) {
        this.data = data;
    }

    public Handler getTarget() {
        return target;
    }

    public void setTarget(Handler target) {
        this.target = target;
    }

    public Runnable getCallback() {
        return callback;
    }

    /** 처리될 시각 (SystemClock.uptimeMillis 기준). */
    public long getWhen() {
        return when;
    }

    /** 받는 Handler에게 보낸다. */
    public void sendToTarget() {
        target.sendMessage(this);
    }

    /** 쪽지를 다시 쓰려고 돌려놓는 것. 메아리는 쪽지를 모아 두지 않으므로 할 일이 없다. */
    public void recycle() {
    }

    @Override
    public String toString() {
        return "{ when=" + when + " what=" + what + " target=" + target + " }";
    }
}
