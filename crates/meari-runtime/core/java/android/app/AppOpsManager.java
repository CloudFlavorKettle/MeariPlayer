/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

/** 앱이 해도 되는 일을 따지는 곳. 메아리는 무엇이든 "된다"고 답한다 (권한 묻기와 같다). */
public class AppOpsManager {
    public static final int MODE_ALLOWED = 0;
    public static final int MODE_IGNORED = 1;
    public static final int MODE_ERRORED = 2;
    public static final int MODE_DEFAULT = 3;
    public static final String OPSTR_COARSE_LOCATION = "android:coarse_location";
    public static final String OPSTR_FINE_LOCATION = "android:fine_location";
    public static final String OPSTR_GET_USAGE_STATS = "android:get_usage_stats";
    public static final String OPSTR_SYSTEM_ALERT_WINDOW = "android:system_alert_window";
    public static final String OPSTR_WRITE_SETTINGS = "android:write_settings";

    /** 권한의 이름에 맞는 "일"의 이름. 따로 따지는 일이 없다고(null) 답한다. */
    public static String permissionToOp(String permission) {
        return null;
    }

    public int checkOp(String op, int uid, String packageName) {
        return MODE_ALLOWED;
    }

    public int checkOpNoThrow(String op, int uid, String packageName) {
        return MODE_ALLOWED;
    }

    public int noteOp(String op, int uid, String packageName) {
        return MODE_ALLOWED;
    }

    public int noteOpNoThrow(String op, int uid, String packageName) {
        return MODE_ALLOWED;
    }

    public int noteProxyOp(String op, String proxiedPackageName) {
        return MODE_ALLOWED;
    }

    public int noteProxyOpNoThrow(String op, String proxiedPackageName) {
        return MODE_ALLOWED;
    }

    public int unsafeCheckOpNoThrow(String op, int uid, String packageName) {
        return MODE_ALLOWED;
    }

    public void checkPackage(int uid, String packageName) {
    }
}
