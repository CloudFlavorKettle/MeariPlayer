/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

import dev.meari.android.Host;
import java.io.File;

/**
 * 공유 저장소(폰의 "내 파일")의 자리. 메아리에서는 앱마다 따로 둔다: 앱 폴더 안의 sdcard
 * 폴더가 이 앱의 공유 저장소다 (앱은 이 컴퓨터의 다른 파일도, 다른 앱의 파일도 보지 못한다).
 * 저장 폴더 없이 연 앱에는 폰에서 저장소를 빼 두었을 때처럼 "없다"고 답한다.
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
        return Host.sharedStorage() != null ? MEDIA_MOUNTED : MEDIA_REMOVED;
    }

    public static String getExternalStorageState(File path) {
        return getExternalStorageState();
    }

    public static String getStorageState(File path) {
        return getExternalStorageState();
    }

    public static File getExternalStorageDirectory() {
        File root = Host.sharedStorage();
        return root != null ? root : new File(ROOT);
    }

    /** 사진·내려받은 것 등 종류별 폴더. 폰에서처럼 폴더를 미리 만들어 두지는 않는다. */
    public static File getExternalStoragePublicDirectory(String type) {
        return new File(getExternalStorageDirectory(), type);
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
        return Host.sharedStorage() != null;
    }
}
