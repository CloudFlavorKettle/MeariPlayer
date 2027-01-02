/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.service.notification;

import android.app.Service;
import android.content.Intent;
import android.os.IBinder;

/** 다른 앱의 알림을 듣는 서비스. 메아리에는 다른 앱이 없어서 아무 알림도 오지 않는다. */
public abstract class NotificationListenerService extends Service {
    public static final String SERVICE_INTERFACE =
            "android.service.notification.NotificationListenerService";

    public IBinder onBind(Intent intent) {
        return null;
    }

    public void onListenerConnected() {
    }

    public void onListenerDisconnected() {
    }

    public void onNotificationPosted(StatusBarNotification sbn) {
    }

    public void onNotificationRemoved(StatusBarNotification sbn) {
    }

    public StatusBarNotification[] getActiveNotifications() {
        return new StatusBarNotification[0];
    }

    public final void cancelNotification(String key) {
    }

    public final void cancelAllNotifications() {
    }
}
