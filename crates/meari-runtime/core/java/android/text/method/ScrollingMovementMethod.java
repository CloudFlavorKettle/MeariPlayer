/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.method;

/** 글자 뷰 안에서 글을 밀어 보게 하는 것. 메아리에서는 하는 일이 없다. */
public class ScrollingMovementMethod implements MovementMethod {
    private static ScrollingMovementMethod instance;

    public static MovementMethod getInstance() {
        if (instance == null) {
            instance = new ScrollingMovementMethod();
        }
        return instance;
    }
}
