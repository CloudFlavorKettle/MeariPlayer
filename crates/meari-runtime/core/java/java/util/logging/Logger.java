/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util.logging;

import java.util.ArrayList;

/**
 * 이름 붙은 기록기. 무게가 정해 둔 것 이상인 기록을 자기와 부모들의 처리기에 넘긴다. 뿌리 기록기는
 * INFO 이상을 표준 오류에 적는다.
 */
public class Logger {
    public static final String GLOBAL_LOGGER_NAME = "global";
    private static Logger root;
    @Deprecated
    public static final Logger global = getLogger(GLOBAL_LOGGER_NAME);

    private final String name;
    private Level level;
    private Logger parent;
    private Filter filter;
    private boolean useParentHandlers = true;
    private final ArrayList<Handler> handlers = new ArrayList<Handler>();

    protected Logger(String name, String resourceBundleName) {
        this.name = name;
    }

    private static synchronized Logger root() {
        if (root == null) {
            root = new Logger("", null);
            root.level = Level.INFO;
            root.handlers.add(new ConsoleHandler());
            LogManager.getLogManager().addLogger(root);
        }
        return root;
    }

    public static Logger getGlobal() {
        return global;
    }

    public static Logger getAnonymousLogger() {
        Logger made = new Logger(null, null);
        made.parent = root();
        return made;
    }

    public static Logger getAnonymousLogger(String resourceBundleName) {
        return getAnonymousLogger();
    }

    public static Logger getLogger(String name, String resourceBundleName) {
        return getLogger(name);
    }

    public static synchronized Logger getLogger(String name) {
        if (name == null) {
            throw new NullPointerException("name == null");
        }
        Logger top = root();
        if (name.length() == 0) {
            return top;
        }
        LogManager manager = LogManager.getLogManager();
        Logger found = manager.getLogger(name);
        if (found == null) {
            found = new Logger(name, null);
            int dot = name.lastIndexOf('.');
            found.parent = dot > 0 ? getLogger(name.substring(0, dot)) : top;
            manager.addLogger(found);
        }
        return found;
    }

    public String getName() { return name; }
    public Logger getParent() { return parent; }
    public void setParent(Logger parent) { this.parent = parent; }
    public Level getLevel() { return level; }
    public void setLevel(Level newLevel) { this.level = newLevel; }
    public Filter getFilter() { return filter; }
    public void setFilter(Filter newFilter) { this.filter = newFilter; }
    public boolean getUseParentHandlers() { return useParentHandlers; }
    public void setUseParentHandlers(boolean notifyParentHandlers) { useParentHandlers = notifyParentHandlers; }
    public String getResourceBundleName() { return null; }

    public void addHandler(Handler handler) {
        if (handler == null) {
            throw new NullPointerException("handler == null");
        }
        handlers.add(handler);
    }

    public void removeHandler(Handler handler) {
        handlers.remove(handler);
    }

    public Handler[] getHandlers() {
        return handlers.toArray(new Handler[handlers.size()]);
    }

    public boolean isLoggable(Level l) {
        Logger at = this;
        while (at != null && at.level == null) {
            at = at.parent;
        }
        int floor = at == null ? Level.INFO.intValue() : at.level.intValue();
        return l.intValue() >= floor && floor != Level.OFF.intValue();
    }

    public void log(LogRecord record) {
        if (!isLoggable(record.getLevel()) || (filter != null && !filter.isLoggable(record))) {
            return;
        }
        Logger at = this;
        while (at != null) {
            Object[] all = at.handlers.toArray();
            for (int i = 0; i < all.length; i++) {
                ((Handler) all[i]).publish(record);
            }
            if (!at.useParentHandlers) {
                break;
            }
            at = at.parent;
        }
    }

    private void write(Level l, String msg, Object[] params, Throwable thrown, String cls, String method) {
        if (!isLoggable(l)) {
            return;
        }
        LogRecord record = new LogRecord(l, msg);
        record.setLoggerName(name);
        record.setParameters(params);
        record.setThrown(thrown);
        record.setSourceClassName(cls);
        record.setSourceMethodName(method);
        log(record);
    }

    public void log(Level l, String msg) { write(l, msg, null, null, null, null); }
    public void log(Level l, String msg, Object param) { write(l, msg, new Object[] {param}, null, null, null); }
    public void log(Level l, String msg, Object[] params) { write(l, msg, params, null, null, null); }
    public void log(Level l, String msg, Throwable thrown) { write(l, msg, null, thrown, null, null); }

    public void logp(Level l, String cls, String method, String msg) { write(l, msg, null, null, cls, method); }
    public void logp(Level l, String cls, String method, String msg, Object param) {
        write(l, msg, new Object[] {param}, null, cls, method);
    }
    public void logp(Level l, String cls, String method, String msg, Object[] params) {
        write(l, msg, params, null, cls, method);
    }
    public void logp(Level l, String cls, String method, String msg, Throwable thrown) {
        write(l, msg, null, thrown, cls, method);
    }

    public void severe(String msg) { log(Level.SEVERE, msg); }
    public void warning(String msg) { log(Level.WARNING, msg); }
    public void info(String msg) { log(Level.INFO, msg); }
    public void config(String msg) { log(Level.CONFIG, msg); }
    public void fine(String msg) { log(Level.FINE, msg); }
    public void finer(String msg) { log(Level.FINER, msg); }
    public void finest(String msg) { log(Level.FINEST, msg); }

    public void entering(String cls, String method) { logp(Level.FINER, cls, method, "ENTRY"); }
    public void entering(String cls, String method, Object param) { logp(Level.FINER, cls, method, "ENTRY {0}", param); }
    public void entering(String cls, String method, Object[] params) { logp(Level.FINER, cls, method, "ENTRY", params); }
    public void exiting(String cls, String method) { logp(Level.FINER, cls, method, "RETURN"); }
    public void exiting(String cls, String method, Object result) { logp(Level.FINER, cls, method, "RETURN {0}", result); }
    public void throwing(String cls, String method, Throwable thrown) { logp(Level.FINER, cls, method, "THROW", thrown); }
}
