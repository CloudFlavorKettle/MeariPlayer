/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.security;

public class KeyManagementException extends KeyException {
    private static final long serialVersionUID = 1L;

    public KeyManagementException() {
    }

    public KeyManagementException(String msg) {
        super(msg);
    }

    public KeyManagementException(String message, Throwable cause) {
        super(message, cause);
    }

    public KeyManagementException(Throwable cause) {
        super(cause);
    }
}
