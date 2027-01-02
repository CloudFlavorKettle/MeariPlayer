/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util.logging;

/** 기록을 받아 어딘가에 내보내는 것. */
public abstract class Handler {
    private Level level = Level.ALL;
    private Formatter formatter;
    private Filter filter;
    private String encoding;

    protected Handler() {
    }

    public abstract void close();

    public abstract void flush();

    public abstract void publish(LogRecord record);

    public String getEncoding() { return encoding; }
    public void setEncoding(String charsetName) { this.encoding = charsetName; }
    public Filter getFilter() { return filter; }
    public void setFilter(Filter newFilter) { this.filter = newFilter; }
    public Formatter getFormatter() { return formatter; }

    public void setFormatter(Formatter newFormatter) {
        if (newFormatter == null) {
            throw new NullPointerException("newFormatter == null");
        }
        this.formatter = newFormatter;
    }

    public Level getLevel() { return level; }

    public void setLevel(Level newLevel) {
        if (newLevel == null) {
            throw new NullPointerException("newLevel == null");
        }
        this.level = newLevel;
    }

    public boolean isLoggable(LogRecord record) {
        if (record == null) {
            throw new NullPointerException("record == null");
        }
        return record.getLevel().intValue() >= level.intValue() && level != Level.OFF
                && (filter == null || filter.isLoggable(record));
    }
}
