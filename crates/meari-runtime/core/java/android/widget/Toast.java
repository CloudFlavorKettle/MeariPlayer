/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import dev.meari.android.Host;

/** 화면 아래쪽에 잠깐 떴다 사라지는 알림. */
public class Toast {
    public static final int LENGTH_SHORT = 0;
    public static final int LENGTH_LONG = 1;

    // 나중에 띄운 알림을 먼저 띄운 알림의 지우기가 지우지 않게 하는 번호.
    private static int serial;

    private final Context context;
    private CharSequence text = "";
    private int duration;
    private int shown = -1;

    public Toast(Context context) {
        this.context = context;
    }

    public static Toast makeText(Context context, CharSequence text, int duration) {
        Toast toast = new Toast(context);
        toast.text = text;
        toast.duration = duration;
        return toast;
    }

    public static Toast makeText(Context context, int resId, int duration) {
        return makeText(context, context.getString(resId), duration);
    }

    public void setText(CharSequence text) {
        this.text = text;
    }

    public void setText(int resId) {
        this.text = context.getString(resId);
    }

    public void setDuration(int duration) {
        this.duration = duration;
    }

    public int getDuration() {
        return duration;
    }

    public void setGravity(int gravity, int xOffset, int yOffset) {
        Host.notice("Toast.setGravity (알림은 항상 아래쪽에 뜬다)");
    }

    public void show() {
        final int mine = ++serial;
        shown = mine;
        Host.toast(String.valueOf(text));
        Host.postToMain(new Runnable() {
            @Override
            public void run() {
                if (serial == mine) {
                    Host.toast(null);
                }
            }
        }, duration == LENGTH_LONG ? 3500 : 2000);
    }

    public void cancel() {
        if (shown == serial) {
            serial++;
            Host.toast(null);
        }
    }
}
