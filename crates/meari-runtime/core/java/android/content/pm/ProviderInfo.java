/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.pm;

/** 다른 앱과 자료를 나누는 곳 하나에 대한 것. 메아리에는 그런 곳이 없어 만들어지지 않는다. */
public final class ProviderInfo {
    public String authority;
    public String name;
    public String packageName;
    public boolean exported;
    public boolean grantUriPermissions;
}
