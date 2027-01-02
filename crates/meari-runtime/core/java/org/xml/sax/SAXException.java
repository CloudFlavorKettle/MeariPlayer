/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package org.xml.sax;

/** XML을 읽다 난 오류. */
public class SAXException extends Exception {
    private final Exception cause;

    public SAXException() {
        this.cause = null;
    }

    public SAXException(String message) {
        super(message);
        this.cause = null;
    }

    public SAXException(Exception e) {
        super(e == null ? null : e.toString());
        this.cause = e;
    }

    public SAXException(String message, Exception e) {
        super(message);
        this.cause = e;
    }

    public Exception getException() {
        return cause;
    }
}
