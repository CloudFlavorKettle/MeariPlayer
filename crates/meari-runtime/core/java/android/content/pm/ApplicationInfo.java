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
}
