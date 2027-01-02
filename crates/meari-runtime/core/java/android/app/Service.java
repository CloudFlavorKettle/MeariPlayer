/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.content.ContextWrapper;
import android.content.Intent;
import android.content.res.Configuration;
import android.os.IBinder;
import dev.meari.android.Components;

/**
 * 화면 없이 도는 부품. 메아리에서는 앱 창이 떠 있는 동안에만 돌고(앱과 같은 메인 스레드에서),
 * 앱이 이 앱의 서비스를 클래스로 가리켜 시작한 것만 된다.
 */
public abstract class Service extends ContextWrapper {
    public static final int START_CONTINUATION_MASK = 0xf;
    public static final int START_STICKY_COMPATIBILITY = 0;
    public static final int START_STICKY = 1;
    public static final int START_NOT_STICKY = 2;
    public static final int START_REDELIVER_INTENT = 3;
    public static final int START_FLAG_REDELIVERY = 1;
    public static final int START_FLAG_RETRY = 2;
    public static final int STOP_FOREGROUND_REMOVE = 1;
    public static final int STOP_FOREGROUND_DETACH = 2;

    private int foregroundId;
    private boolean foreground;

    public Service() {
        super(null);
    }

    public final Application getApplication() {
        return (Application) getApplicationContext();
    }

    public void onCreate() {
    }

    @Deprecated
    public void onStart(Intent intent, int startId) {
    }

    public int onStartCommand(Intent intent, int flags, int startId) {
        onStart(intent, startId);
        return START_STICKY;
    }

    public void onDestroy() {
    }

    public void onConfigurationChanged(Configuration newConfig) {
    }

    public void onLowMemory() {
    }

    public void onTrimMemory(int level) {
    }

    public abstract IBinder onBind(Intent intent);

    public boolean onUnbind(Intent intent) {
        return false;
    }

    public void onRebind(Intent intent) {
    }

    public void onTaskRemoved(Intent rootIntent) {
    }

    public final void stopSelf() {
        Components.stopSelf(this);
    }

    public final void stopSelf(int startId) {
        Components.stopSelf(this);
    }

    public final boolean stopSelfResult(int startId) {
        Components.stopSelf(this);
        return true;
    }

    /** 이 서비스가 하는 일을 알림으로 보여 준다. */
    public final void startForeground(int id, Notification notification) {
        if (foreground && foregroundId != id) {
            NotificationManager.remove(null, foregroundId);
        }
        foreground = true;
        foregroundId = id;
        if (notification != null) {
            notification.flags |= Notification.FLAG_FOREGROUND_SERVICE
                    | Notification.FLAG_ONGOING_EVENT;
            NotificationManager.post(null, id, notification);
        }
    }

    public final void startForeground(int id, Notification notification,
            int foregroundServiceType) {
        startForeground(id, notification);
    }

    public final void stopForeground(boolean removeNotification) {
        if (foreground && removeNotification) {
            NotificationManager.remove(null, foregroundId);
        }
        foreground = false;
    }

    public final void stopForeground(int flags) {
        stopForeground((flags & STOP_FOREGROUND_REMOVE) != 0);
    }
}
