/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.content.Context;
import android.content.Intent;
import android.os.Bundle;
import android.os.Handler;
import android.util.AndroidException;
import dev.meari.android.Components;
import java.util.ArrayList;

/**
 * 나중에 할 일(화면 열기, 방송 보내기, 서비스 시작하기)을 적어 둔 표. 알림을 눌렀을 때나
 * 알람이 울릴 때 쓰인다. 메아리에서는 이 앱 안에서만, 앱이 떠 있는 동안에만 쓰인다.
 */
public final class PendingIntent implements android.os.Parcelable {
    public static final int FLAG_ONE_SHOT = 1 << 30;
    public static final int FLAG_NO_CREATE = 1 << 29;
    public static final int FLAG_CANCEL_CURRENT = 1 << 28;
    public static final int FLAG_UPDATE_CURRENT = 1 << 27;
    public static final int FLAG_IMMUTABLE = 1 << 26;
    public static final int FLAG_MUTABLE = 1 << 25;

    public static class CanceledException extends AndroidException {
        public CanceledException() {
        }

        public CanceledException(String name) {
            super(name);
        }

        public CanceledException(Exception cause) {
            super(cause);
        }
    }

    public interface OnFinished {
        void onSendFinished(PendingIntent pendingIntent, Intent intent, int resultCode,
                String resultData, Bundle resultExtras);
    }

    private static final int ACTIVITY = 0;
    private static final int BROADCAST = 1;
    private static final int SERVICE = 2;

    private static final ArrayList<PendingIntent> live = new ArrayList<PendingIntent>();

    private final int kind;
    private final Context context;
    private final int requestCode;
    private final boolean oneShot;
    private Intent intent;
    private boolean cancelled;

    private PendingIntent(int kind, Context context, int requestCode, Intent intent, int flags) {
        this.kind = kind;
        this.context = context;
        this.requestCode = requestCode;
        this.intent = new Intent(intent);
        this.oneShot = (flags & FLAG_ONE_SHOT) != 0;
    }

    private static PendingIntent get(int kind, Context context, int requestCode, Intent intent,
            int flags) {
        if (intent == null) {
            throw new NullPointerException("intent == null");
        }
        // 폰에서처럼: 종류·번호·Intent(덧붙인 값은 빼고)가 같으면 같은 표다.
        PendingIntent existing = null;
        for (PendingIntent candidate : live) {
            if (candidate.kind == kind && candidate.requestCode == requestCode
                    && candidate.intent.filterEquals(intent)) {
                existing = candidate;
                break;
            }
        }
        if ((flags & FLAG_NO_CREATE) != 0) {
            return existing;
        }
        if (existing != null && (flags & FLAG_CANCEL_CURRENT) != 0) {
            existing.cancel();
            existing = null;
        }
        if (existing != null) {
            if ((flags & FLAG_UPDATE_CURRENT) != 0) {
                existing.intent = new Intent(intent);
            }
            return existing;
        }
        PendingIntent made = new PendingIntent(kind, context, requestCode, intent, flags);
        live.add(made);
        return made;
    }

    public static PendingIntent getActivity(Context context, int requestCode, Intent intent,
            int flags) {
        return get(ACTIVITY, context, requestCode, intent, flags);
    }

    public static PendingIntent getActivity(Context context, int requestCode, Intent intent,
            int flags, Bundle options) {
        return get(ACTIVITY, context, requestCode, intent, flags);
    }

    public static PendingIntent getBroadcast(Context context, int requestCode, Intent intent,
            int flags) {
        return get(BROADCAST, context, requestCode, intent, flags);
    }

    public static PendingIntent getService(Context context, int requestCode, Intent intent,
            int flags) {
        return get(SERVICE, context, requestCode, intent, flags);
    }

    public static PendingIntent getForegroundService(Context context, int requestCode,
            Intent intent, int flags) {
        return get(SERVICE, context, requestCode, intent, flags);
    }

    /** 적어 둔 일을 한다. */
    public void send() throws CanceledException {
        if (cancelled) {
            throw new CanceledException();
        }
        Intent copy = new Intent(intent);
        if (oneShot) {
            cancel();
        }
        switch (kind) {
            case ACTIVITY:
                context.startActivity(copy);
                break;
            case BROADCAST:
                Components.sendBroadcast(context, copy);
                break;
            default:
                Components.startService(context, copy);
                break;
        }
    }

    public void send(int code) throws CanceledException {
        send();
    }

    public void send(Context context, int code, Intent fillIn) throws CanceledException {
        if (fillIn != null && fillIn.getExtras() != null && !cancelled) {
            intent.putExtras(fillIn.getExtras());
        }
        send();
    }

    public void send(int code, OnFinished onFinished, Handler handler) throws CanceledException {
        send();
        if (onFinished != null) {
            onFinished.onSendFinished(this, intent, code, null, null);
        }
    }

    public void cancel() {
        cancelled = true;
        live.remove(this);
    }

    public String getCreatorPackage() {
        return context == null ? null : context.getPackageName();
    }

    public String getTargetPackage() {
        return getCreatorPackage();
    }

    public int getCreatorUid() {
        return 10000;
    }

    public boolean isActivity() {
        return kind == ACTIVITY;
    }

    public boolean isBroadcast() {
        return kind == BROADCAST;
    }

    public boolean isService() {
        return kind == SERVICE;
    }

    public boolean isForegroundService() {
        return kind == SERVICE;
    }

    public boolean isImmutable() {
        return true;
    }

    public int describeContents() {
        return 0;
    }

    public void writeToParcel(android.os.Parcel dest, int flags) {
        dest.writeValue(this);
    }
}
