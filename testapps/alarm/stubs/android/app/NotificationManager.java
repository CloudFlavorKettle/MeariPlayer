// 컴파일할 때만 쓰는 껍데기: 이 앱을 빌드하는 android.jar(API 23)에 없는 새 API의 모양만 적었다.
// APK에는 들어가지 않는다 (실행할 때는 메아리의 것이 쓰인다).
package android.app;

public class NotificationManager {
    public static final int IMPORTANCE_DEFAULT = 3;

    public native void notify(int id, Notification notification);

    public native void cancel(int id);

    public native void cancelAll();

    public native void createNotificationChannel(NotificationChannel channel);

    public native NotificationChannel getNotificationChannel(String channelId);
}
