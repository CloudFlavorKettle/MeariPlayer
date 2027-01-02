/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.pm;

public class PermissionInfo extends PackageItemInfo {
    public static final int PROTECTION_NORMAL = 0;
    public static final int PROTECTION_DANGEROUS = 1;
    public static final int PROTECTION_SIGNATURE = 2;
    public int protectionLevel;
    public String group;
    public int flags;
    public int descriptionRes;
    public CharSequence nonLocalizedDescription;

    public PermissionInfo() {
    }
}
