/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.time.format;

import java.time.DateTimeException;

/** 글을 날짜·시각으로 읽지 못했다. */
public class DateTimeParseException extends DateTimeException {
    private final String parsed;
    private final int index;

    public DateTimeParseException(String message, CharSequence parsed, int index) {
        super(message);
        this.parsed = parsed.toString();
        this.index = index;
    }

    public DateTimeParseException(
            String message, CharSequence parsed, int index, Throwable cause) {
        super(message, cause);
        this.parsed = parsed.toString();
        this.index = index;
    }

    public String getParsedString() {
        return parsed;
    }

    public int getErrorIndex() {
        return index;
    }
}
