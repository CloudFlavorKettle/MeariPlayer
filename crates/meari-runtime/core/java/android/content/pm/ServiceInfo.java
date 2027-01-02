/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.pm;

public class ServiceInfo extends ComponentInfo {
    public static final int FLAG_STOP_WITH_TASK = 0x0001;
    public static final int FLAG_ISOLATED_PROCESS = 0x0002;
    public static final int FLAG_SINGLE_USER = 0x40000000;
    public String permission;
    public int flags;

    public ServiceInfo() {
    }
}
