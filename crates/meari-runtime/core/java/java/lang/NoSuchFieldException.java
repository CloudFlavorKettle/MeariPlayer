/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.lang;

/** 그 이름의 필드가 없을 때. */
public class NoSuchFieldException extends Exception {
    public NoSuchFieldException() {
    }

    public NoSuchFieldException(String detailMessage) {
        super(detailMessage);
    }
}
