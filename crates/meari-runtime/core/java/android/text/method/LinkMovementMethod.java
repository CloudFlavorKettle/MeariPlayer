/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.method;

/** 글 안의 링크를 누를 수 있게 하는 것. 메아리의 글자 뷰에는 링크가 없어 하는 일이 없다. */
public class LinkMovementMethod implements MovementMethod {
    private static LinkMovementMethod instance;

    public static MovementMethod getInstance() {
        if (instance == null) {
            instance = new LinkMovementMethod();
        }
        return instance;
    }
}
