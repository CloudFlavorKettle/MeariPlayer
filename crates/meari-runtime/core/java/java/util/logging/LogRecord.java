/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util.logging;

import java.io.Serializable;

/** 기록 한 줄. */
public class LogRecord implements Serializable {
    private static long nextSequence;

    private Level level;
    private String message;
    private String loggerName;
    private String sourceClassName;
    private String sourceMethodName;
    private Object[] parameters;
    private Throwable thrown;
    private long millis;
    private long sequenceNumber;
    private int threadId;

    public LogRecord(Level level, String msg) {
        if (level == null) {
            throw new NullPointerException("level == null");
        }
        this.level = level;
        this.message = msg;
        this.millis = System.currentTimeMillis();
        this.sequenceNumber = nextSequence++;
    }

    public Level getLevel() { return level; }
    public void setLevel(Level level) { this.level = level; }
    public String getLoggerName() { return loggerName; }
    public void setLoggerName(String loggerName) { this.loggerName = loggerName; }
    public String getMessage() { return message; }
    public void setMessage(String message) { this.message = message; }
    public long getMillis() { return millis; }
    public void setMillis(long millis) { this.millis = millis; }
    public Object[] getParameters() { return parameters; }
    public void setParameters(Object[] parameters) { this.parameters = parameters; }
    public long getSequenceNumber() { return sequenceNumber; }
    public void setSequenceNumber(long seq) { this.sequenceNumber = seq; }
    public String getSourceClassName() { return sourceClassName; }
    public void setSourceClassName(String name) { this.sourceClassName = name; }
    public String getSourceMethodName() { return sourceMethodName; }
    public void setSourceMethodName(String name) { this.sourceMethodName = name; }
    public int getThreadID() { return threadId; }
    public void setThreadID(int threadID) { this.threadId = threadID; }
    public Throwable getThrown() { return thrown; }
    public void setThrown(Throwable thrown) { this.thrown = thrown; }
    public String getResourceBundleName() { return null; }
}
