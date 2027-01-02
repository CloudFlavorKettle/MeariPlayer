/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util.logging;

public class SimpleFormatter extends Formatter {
    public SimpleFormatter() {
    }

    @Override
    public String format(LogRecord record) {
        StringBuilder out = new StringBuilder();
        out.append(record.getLevel().getName()).append(": ");
        if (record.getLoggerName() != null) {
            out.append(record.getLoggerName()).append(": ");
        }
        out.append(formatMessage(record)).append('\n');
        if (record.getThrown() != null) {
            out.append(record.getThrown()).append('\n');
        }
        return out.toString();
    }
}
