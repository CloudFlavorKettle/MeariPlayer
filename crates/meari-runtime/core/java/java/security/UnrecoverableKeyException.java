/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.security;

public class UnrecoverableKeyException extends GeneralSecurityException {
    private static final long serialVersionUID = 1L;

    public UnrecoverableKeyException() {
    }

    public UnrecoverableKeyException(String msg) {
        super(msg);
    }

    public UnrecoverableKeyException(String message, Throwable cause) {
        super(message, cause);
    }

    public UnrecoverableKeyException(Throwable cause) {
        super(cause);
    }
}
