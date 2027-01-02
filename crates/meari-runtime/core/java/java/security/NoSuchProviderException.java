/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.security;

public class NoSuchProviderException extends GeneralSecurityException {
    private static final long serialVersionUID = 1L;

    public NoSuchProviderException() {
    }

    public NoSuchProviderException(String msg) {
        super(msg);
    }

    public NoSuchProviderException(String message, Throwable cause) {
        super(message, cause);
    }

    public NoSuchProviderException(Throwable cause) {
        super(cause);
    }
}
