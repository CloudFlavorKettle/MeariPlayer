/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util.logging;

import java.util.Collections;
import java.util.Enumeration;
import java.util.HashMap;

/** 이름 붙은 기록기들을 쥐고 있는 것. 설정 파일은 읽지 않는다. */
public class LogManager {
    private static final LogManager manager = new LogManager();
    final HashMap<String, Logger> loggers = new HashMap<String, Logger>();

    protected LogManager() {
    }

    public static LogManager getLogManager() {
        return manager;
    }

    public synchronized Logger getLogger(String name) {
        return loggers.get(name);
    }

    public synchronized boolean addLogger(Logger logger) {
        String name = logger.getName();
        if (loggers.containsKey(name)) {
            return false;
        }
        loggers.put(name, logger);
        return true;
    }

    public synchronized Enumeration<String> getLoggerNames() {
        return Collections.enumeration(new java.util.ArrayList<String>(loggers.keySet()));
    }

    public String getProperty(String name) {
        return null;
    }

    public void readConfiguration() {
    }

    public void readConfiguration(java.io.InputStream ins) {
    }

    public void reset() {
    }

    public void checkAccess() {
    }
}
