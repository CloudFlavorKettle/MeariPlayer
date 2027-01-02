/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.system;

/** 운영체제의 요청이 실패했다는 예외 (실패 번호를 담는다). */
public final class ErrnoException extends Exception {
    private final String functionName;
    public final int errno;

    public ErrnoException(String functionName, int errno) {
        this.functionName = functionName;
        this.errno = errno;
    }

    public ErrnoException(String functionName, int errno, Throwable cause) {
        super(cause);
        this.functionName = functionName;
        this.errno = errno;
    }

    /** 같은 실패를 IOException으로 바꿔 만든다 (던지는 것은 부른 쪽이다). */
    public java.io.IOException rethrowAsIOException() throws java.io.IOException {
        java.io.IOException made = new java.io.IOException(getMessage());
        made.initCause(this);
        throw made;
    }

    public java.net.SocketException rethrowAsSocketException() throws java.net.SocketException {
        throw new java.net.SocketException(getMessage());
    }

    @Override
    public String getMessage() {
        return functionName + " failed: errno " + errno;
    }
}
