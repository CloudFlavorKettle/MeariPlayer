/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

import android.content.pm.PackageManager;
import android.content.res.Configuration;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.view.Display;
import dev.meari.android.Host;
import java.io.File;

/** 런타임이 Rust로 구현한 Context에 덧붙이는 메서드들 (`Runtime::graft`). */
public final class ContextMore {
    private ContextMore() {
    }

    public static void startActivity(Context c, Intent intent, Bundle options) { c.startActivity(intent); }
    public static void startActivities(Context c, Intent[] intents) {
        for (int i = 0; i < intents.length; i++) {
            c.startActivity(intents[i]);
        }
    }
    public static void startActivities(Context c, Intent[] intents, Bundle options) { startActivities(c, intents); }

    public static void sendOrderedBroadcast(Context c, Intent intent, String receiverPermission,
            BroadcastReceiver resultReceiver, Handler scheduler, int initialCode, String initialData,
            Bundle initialExtras) {
        c.sendOrderedBroadcast(intent, receiverPermission);
    }

    // 공유 저장소는 앱마다 하나뿐이다.
    public static File[] getExternalCacheDirs(Context c) { return new File[] {c.getExternalCacheDir()}; }
    public static File[] getObbDirs(Context c) { return new File[] {c.getObbDir()}; }
    public static File[] getExternalMediaDirs(Context c) { return new File[] {c.getExternalFilesDir(null)}; }

    // 설정(언어, 화면 크기 등)이나 화면을 달리한 Context: 메아리에는 설정이 하나뿐이다.
    public static Context createConfigurationContext(Context c, Configuration overrideConfiguration) { return c; }
    public static Context createDisplayContext(Context c, Display display) { return c; }
    public static Context createPackageContext(Context c, String packageName, int flags)
            throws PackageManager.NameNotFoundException {
        if (!c.getPackageName().equals(packageName)) {
            throw new PackageManager.NameNotFoundException(packageName);
        }
        return c;
    }

    public static String getSystemServiceName(Context c, Class<?> serviceClass) {
        String name = serviceClass.getName();
        if (name.equals("android.view.WindowManager")) return "window";
        if (name.equals("android.view.LayoutInflater")) return "layout_inflater";
        if (name.equals("android.app.ActivityManager")) return "activity";
        if (name.equals("android.os.PowerManager")) return "power";
        if (name.equals("android.app.AlarmManager")) return "alarm";
        if (name.equals("android.app.NotificationManager")) return "notification";
        if (name.equals("android.view.inputmethod.InputMethodManager")) return "input_method";
        if (name.equals("android.content.ClipboardManager")) return "clipboard";
        if (name.equals("android.net.ConnectivityManager")) return "connectivity";
        if (name.equals("android.media.AudioManager")) return "audio";
        if (name.equals("android.os.Vibrator")) return "vibrator";
        if (name.equals("android.location.LocationManager")) return "location";
        if (name.equals("android.view.accessibility.AccessibilityManager")) return "accessibility";
        return null;
    }

    // 주소(Uri)별 권한: 메아리에는 다른 앱이 없어서 지킬 것이 없다. 언제나 허락됨.
    public static int checkCallingOrSelfUriPermission(Context c, Uri uri, int modeFlags) { return PackageManager.PERMISSION_GRANTED; }
    public static int checkUriPermission(Context c, Uri uri, int pid, int uid, int modeFlags) { return PackageManager.PERMISSION_GRANTED; }
    public static int checkCallingUriPermission(Context c, Uri uri, int modeFlags) { return PackageManager.PERMISSION_GRANTED; }
    public static void grantUriPermission(Context c, String toPackage, Uri uri, int modeFlags) { }
    public static void revokeUriPermission(Context c, Uri uri, int modeFlags) { }
    public static void enforceCallingOrSelfPermission(Context c, String permission, String message) { }
    public static void enforceCallingPermission(Context c, String permission, String message) { }
    public static void enforcePermission(Context c, String permission, int pid, int uid, String message) { }
    public static int checkPermission(Context c, String permission, int pid, int uid) { return PackageManager.PERMISSION_GRANTED; }
    public static int checkCallingPermission(Context c, String permission) { return PackageManager.PERMISSION_GRANTED; }
    public static boolean isRestricted(Context c) { return false; }
}
