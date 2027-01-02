// 컴파일할 때만 쓰는 껍데기: 이 앱을 빌드하는 android.jar(API 23)에 없는 새 API의 모양만 적었다.
// APK에는 들어가지 않는다 (실행할 때는 메아리의 것이 쓰인다).
package android.app;

public final class NotificationChannel {
    public NotificationChannel(String id, CharSequence name, int importance) {
    }

    public native void setDescription(String description);

    public native String getId();
}
