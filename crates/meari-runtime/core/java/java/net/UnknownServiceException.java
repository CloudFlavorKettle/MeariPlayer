/*
 * 메아리 플레이어의 자바 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.net;

public class UnknownServiceException extends java.io.IOException {
    public UnknownServiceException() {
    }

    public UnknownServiceException(String detailMessage) {
        super(detailMessage);
    }
}
