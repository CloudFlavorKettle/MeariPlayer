/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다. 스레드를 번갈아 실행하는 일은 런타임이 한다.
 */
package java.lang;

/** 따로 진행되는 실행 하나. */
public class Thread implements Runnable {
    public static final int MIN_PRIORITY = 1;
    public static final int NORM_PRIORITY = 5;
    public static final int MAX_PRIORITY = 10;

    /** 스레드에서 아무도 받지 않은 예외를 넘겨받는 것. */
    public interface UncaughtExceptionHandler {
        void uncaughtException(Thread thread, Throwable error);
    }

    public enum State {
        NEW, RUNNABLE, BLOCKED, WAITING, TIMED_WAITING, TERMINATED
    }

    private static int created;
    private static UncaughtExceptionHandler defaultHandler;

    private final Runnable target;
    private final long id;
    private String name;
    private int priority = NORM_PRIORITY;
    private boolean daemon;
    boolean hasBeenStarted;
    private UncaughtExceptionHandler handler;

    public Thread() {
        this((Runnable) null, (String) null);
    }

    public Thread(Runnable target) {
        this(target, null);
    }

    public Thread(String name) {
        this((Runnable) null, name);
    }

    public Thread(Runnable target, String name) {
        this.target = target;
        this.id = ++created;
        this.name = name != null ? name : "Thread-" + id;
    }

    // 아래 넷은 가져오지 않은 AOSP 소스(ThreadLocal, ThreadGroup 등)가 컴파일될 때 찾는
    // 이름이라 모양만 둔다. java.lang 밖에서는 보이지 않고, 메아리는 쓰지 않는다.
    ThreadLocal.Values localValues;
    ThreadLocal.Values inheritableValues;

    /** 스레드 묶음은 없다: 언제나 null. */
    public final ThreadGroup getThreadGroup() {
        return null;
    }

    // 스레드 묶음과 스택 크기를 받는 생성자들: 둘 다 쓰지 않는다.

    public Thread(ThreadGroup group, Runnable target) {
        this(target, null);
    }

    public Thread(ThreadGroup group, String name) {
        this((Runnable) null, name);
    }

    public Thread(ThreadGroup group, Runnable target, String name) {
        this(target, name);
    }

    public Thread(ThreadGroup group, Runnable target, String name, long stackSize) {
        this(target, name);
    }

    private ClassLoader contextClassLoader;

    /** 클래스를 찾는 이는 앱 전체에 하나뿐이다. */
    public ClassLoader getContextClassLoader() {
        return contextClassLoader != null ? contextClassLoader : ClassLoader.getSystemClassLoader();
    }

    public void setContextClassLoader(ClassLoader loader) {
        contextClassLoader = loader;
    }

    /**
     * 스레드의 상태. 메아리는 시작 전·끝남·그 사이만 가린다: 도는 중에는 기다리고 있더라도
     * RUNNABLE이라고 답한다.
     */
    public State getState() {
        if (!hasBeenStarted) {
            return State.NEW;
        }
        return isAlive() ? State.RUNNABLE : State.TERMINATED;
    }

    public final void join(long millis, int nanos) throws InterruptedException {
        join(nanos > 0 ? millis + 1 : millis);
    }

    void resume() {
    }

    void stop() {
    }

    void suspend() {
    }

    // 멈춰 두기 (LockSupport.park). 스레드마다 "깨워도 좋다"는 표가 하나 있다: unpark가 표를
    // 주고, park는 표가 있으면 바로 돌아오고 없으면 표가 올 때까지 기다린다.
    private final Object parkLock = new Object();
    private boolean parkPermit;
    /** LockSupport가 적어 두는 "무엇 때문에 멈췄는지". 필드 이름은 AOSP의 것과 같아야 한다. */
    private volatile Object parkBlocker;

    /** 이 스레드를 깨운다 (멈춰 있지 않으면 다음에 멈출 때 바로 돌아온다). */
    public final void unpark() {
        synchronized (parkLock) {
            parkPermit = true;
            parkLock.notifyAll();
        }
    }

    /** 지금 스레드(이 객체)를 멈춰 둔다. nanos가 0이면 끝없이. */
    public final void parkFor(long nanos) {
        synchronized (parkLock) {
            if (!parkPermit && !isInterrupted()) {
                try {
                    if (nanos == 0) {
                        parkLock.wait();
                    } else {
                        parkLock.wait(Math.max(1, (nanos + 999999) / 1000000));
                    }
                } catch (InterruptedException e) {
                    // 가로막힌 것은 표시만 남기고 돌아간다.
                    interrupt();
                }
            }
            parkPermit = false;
        }
    }

    /** 그 시각(System.currentTimeMillis의 값)까지 멈춰 둔다. */
    public final void parkUntil(long time) {
        long delay = time - System.currentTimeMillis();
        if (delay <= 0) {
            synchronized (parkLock) {
                parkPermit = false;
            }
        } else {
            parkFor(delay * 1000000);
        }
    }

    private native void nStart();

    private static native void nSleep(long millis) throws InterruptedException;

    private native void nJoin(long millis) throws InterruptedException;

    /** 스레드마다 따로 두는 값(ThreadLocal)의 열쇠. main이 0. */
    private native int nIndex();

    /** 런타임이 부른다: 처음부터 돌고 있던 main 스레드의 객체다. */
    final void markStarted() {
        hasBeenStarted = true;
    }

    /** 스레드가 할 일. 따로 정하지 않으면 만들 때 받은 Runnable을 실행한다. */
    @Override
    public void run() {
        if (target != null) {
            target.run();
        }
    }

    /** 이 스레드를 돌리기 시작한다. 한 번만 부를 수 있다. */
    public void start() {
        if (hasBeenStarted) {
            throw new IllegalThreadStateException("Thread already hasBeenStarted");
        }
        hasBeenStarted = true;
        nStart();
    }

    public static native Thread currentThread();

    public static void sleep(long millis) throws InterruptedException {
        nSleep(millis);
    }

    public static void sleep(long millis, int nanos) throws InterruptedException {
        if (nanos < 0 || nanos > 999999) {
            throw new IllegalArgumentException("nanos out of range");
        }
        // 밀리초보다 잘게는 재지 않는다. 남는 것은 올린다.
        nSleep(nanos > 0 ? millis + 1 : millis);
    }

    /** 다른 스레드에게 차례를 넘긴다. */
    public static native void yield();

    /** 이 스레드가 끝날 때까지 기다린다. */
    public final void join() throws InterruptedException {
        nJoin(0);
    }

    /** 이 스레드가 끝나거나 millis가 지날 때까지 기다린다. 0이면 끝날 때까지. */
    public final void join(long millis) throws InterruptedException {
        nJoin(millis);
    }

    /** 시작했고 아직 끝나지 않았는가. */
    public final native boolean isAlive();

    /** 잠들었거나 기다리는 스레드를 깨운다 (그 자리에서 InterruptedException이 난다). */
    public native void interrupt();

    public native boolean isInterrupted();

    /** 지금 스레드가 깨우기 요청을 받았는지 보고, 받았으면 지운다. */
    public static native boolean interrupted();

    public static native boolean holdsLock(Object object);

    public final String getName() {
        return name;
    }

    public final void setName(String name) {
        if (name == null) {
            throw new NullPointerException("name == null");
        }
        this.name = name;
    }

    public long getId() {
        return id;
    }

    public final int getPriority() {
        return priority;
    }

    /** 값만 기억한다. 스레드들은 같은 몫으로 번갈아 돈다. */
    public final void setPriority(int priority) {
        if (priority < MIN_PRIORITY || priority > MAX_PRIORITY) {
            throw new IllegalArgumentException("Priority out of range: " + priority);
        }
        this.priority = priority;
    }

    public final boolean isDaemon() {
        return daemon;
    }

    public final void setDaemon(boolean daemon) {
        if (hasBeenStarted) {
            throw new IllegalThreadStateException("Thread already hasBeenStarted");
        }
        this.daemon = daemon;
    }

    public UncaughtExceptionHandler getUncaughtExceptionHandler() {
        return handler;
    }

    /** 값만 기억한다. 스레드에서 아무도 받지 않은 예외가 나면 폰에서처럼 앱이 멈춘다. */
    public void setUncaughtExceptionHandler(UncaughtExceptionHandler handler) {
        this.handler = handler;
    }

    public static UncaughtExceptionHandler getDefaultUncaughtExceptionHandler() {
        return defaultHandler;
    }

    public static void setDefaultUncaughtExceptionHandler(UncaughtExceptionHandler handler) {
        defaultHandler = handler;
    }

    /** ThreadLocal이 쓴다. */
    static int currentIndex() {
        return currentThread().nIndex();
    }

    @Override
    public String toString() {
        return "Thread[" + name + "," + priority + ",main]";
    }

    /** 이 스레드가 지금 어디를 돌고 있는지. 메아리는 알려 주지 못한다: 언제나 비어 있다. */
    public StackTraceElement[] getStackTrace() {
        return new StackTraceElement[0];
    }
}
