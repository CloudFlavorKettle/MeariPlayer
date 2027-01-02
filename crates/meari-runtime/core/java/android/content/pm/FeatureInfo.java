/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.pm;

public class FeatureInfo {
    public static final int GL_ES_VERSION_UNDEFINED = 0;
    public String name;
    public int reqGlEsVersion;
    public int flags;

    public FeatureInfo() {
    }
}
