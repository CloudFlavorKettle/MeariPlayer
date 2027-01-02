/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package org.xml.sax;

/** XML의 문법이 틀렸다. */
public class SAXParseException extends SAXException {
    private final int line;
    private final int column;

    public SAXParseException(String message, String publicId, String systemId, int line,
            int column) {
        super(message);
        this.line = line;
        this.column = column;
    }

    public int getLineNumber() {
        return line;
    }

    public int getColumnNumber() {
        return column;
    }
}
