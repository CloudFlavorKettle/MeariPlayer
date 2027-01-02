/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.method;

public class HideReturnsTransformationMethod extends ReplacementTransformationMethod {
    private static HideReturnsTransformationMethod instance;

    protected char[] getOriginal() {
        return new char[] {'\r'};
    }

    protected char[] getReplacement() {
        return new char[] {'\uFEFF'};
    }

    public static HideReturnsTransformationMethod getInstance() {
        if (instance == null) {
            instance = new HideReturnsTransformationMethod();
        }
        return instance;
    }
}
