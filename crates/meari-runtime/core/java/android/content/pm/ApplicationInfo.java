/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.pm;

/** 앱에 대한 정보 가운데 매니페스트의 application 요소에서 온 것. */
public class ApplicationInfo {
    public static final int FLAG_DEBUGGABLE = 2;
    public String packageName;
    public String dataDir;
    public int flags;
    public int targetSdkVersion = 23;
    public int icon;
    public int labelRes;
    public String name;
    public String className;
    public String processName;
    public int theme;
    public int uid = 10000;
    public int minSdkVersion = 1;
    public String sourceDir;
    public String publicSourceDir;
    public String nativeLibraryDir;
    public android.os.Bundle metaData;
    public boolean enabled = true;
    public static final int FLAG_SYSTEM = 1;
    public static final int FLAG_SUPPORTS_RTL = 1 << 22;
    public static final int FLAG_LARGE_HEAP = 1 << 20;

    /** 앱의 이름. 메아리에서는 자기 앱뿐이다. */
    public CharSequence loadLabel(PackageManager pm) {
        return dev.meari.android.Host.appLabel();
    }
}
