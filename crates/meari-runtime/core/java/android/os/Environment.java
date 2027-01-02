/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

import dev.meari.android.Host;
import java.io.File;

/**
 * 공유 저장소(SD 카드)의 자리. 메아리는 앱을 앱 폴더 안에 가둬 두고 공유 저장소를 잇지
 * 않았다: 폰에서 저장소를 빼 두었을 때처럼 "없다"고 답한다. 경로는 폰의 것을 그대로 주지만
 * 그곳에는 아무것도 없고 쓸 수도 없다.
 */
public class Environment {
    public static final String MEDIA_MOUNTED = "mounted";
    public static final String MEDIA_MOUNTED_READ_ONLY = "mounted_ro";
    public static final String MEDIA_REMOVED = "removed";
    public static final String MEDIA_UNMOUNTED = "unmounted";
    public static final String MEDIA_UNKNOWN = "unknown";

    public static String DIRECTORY_MUSIC = "Music";
    public static String DIRECTORY_PODCASTS = "Podcasts";
    public static String DIRECTORY_RINGTONES = "Ringtones";
    public static String DIRECTORY_ALARMS = "Alarms";
    public static String DIRECTORY_NOTIFICATIONS = "Notifications";
    public static String DIRECTORY_PICTURES = "Pictures";
    public static String DIRECTORY_MOVIES = "Movies";
    public static String DIRECTORY_DOWNLOADS = "Download";
    public static String DIRECTORY_DCIM = "DCIM";
    public static String DIRECTORY_DOCUMENTS = "Documents";

    private static final String ROOT = "/storage/emulated/0";

    public static String getExternalStorageState() {
        Host.notice("Environment.getExternalStorageState (공유 저장소 없음)");
        return MEDIA_REMOVED;
    }

    public static String getExternalStorageState(File path) {
        return getExternalStorageState();
    }

    public static File getExternalStorageDirectory() {
        Host.notice("Environment.getExternalStorageDirectory (공유 저장소 없음)");
        return new File(ROOT);
    }

    public static File getExternalStoragePublicDirectory(String type) {
        Host.notice("Environment.getExternalStoragePublicDirectory (공유 저장소 없음)");
        return new File(ROOT, type);
    }

    public static File getDataDirectory() {
        return new File("/data");
    }

    public static File getRootDirectory() {
        return new File("/system");
    }

    public static File getDownloadCacheDirectory() {
        return new File("/cache");
    }

    public static boolean isExternalStorageRemovable() {
        return false;
    }

    public static boolean isExternalStorageEmulated() {
        return true;
    }

    public static boolean isExternalStorageManager() {
        return false;
    }
}
