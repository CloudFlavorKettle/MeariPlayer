/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util.logging;

/** 기록을 표준 오류로 내보낸다. */
public class ConsoleHandler extends Handler {
    public ConsoleHandler() {
        setLevel(Level.INFO);
        setFormatter(new SimpleFormatter());
    }

    @Override
    public void close() {
    }

    @Override
    public void flush() {
    }

    @Override
    public void publish(LogRecord record) {
        if (isLoggable(record)) {
            System.err.print(getFormatter().format(record));
        }
    }
}
