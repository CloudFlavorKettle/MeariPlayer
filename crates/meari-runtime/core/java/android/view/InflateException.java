/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

/** 화면 XML로 뷰를 만들다 난 오류. */
public class InflateException extends RuntimeException {
    public InflateException() {
    }

    public InflateException(String message) {
        super(message);
    }

    public InflateException(String message, Throwable cause) {
        super(message, cause);
    }

    public InflateException(Throwable cause) {
        super(cause);
    }
}
