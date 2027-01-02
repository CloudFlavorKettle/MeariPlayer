/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/** 자기 줄(Looper)을 가진 스레드. 시작하면 줄을 만들고, 끝내라고 할 때까지 쪽지를 기다리며 돈다. */
public class HandlerThread extends Thread {
    private final int priority;
    private Looper looper;
    private boolean ready;

    public HandlerThread(String name) {
        super(name);
        priority = 0;
    }

    public HandlerThread(String name, int priority) {
        super(name);
        this.priority = priority;
    }

    protected void onLooperPrepared() {
    }

    @Override
    public void run() {
        Looper.prepare();
        synchronized (this) {
            looper = Looper.myLooper();
            ready = true;
            notifyAll();
        }
        onLooperPrepared();
        Looper.loop();
    }

    /** 이 스레드의 줄. 스레드가 줄을 만들 때까지 기다린다. 시작하지 않았으면 null. */
    public Looper getLooper() {
        if (!isAlive()) {
            return null;
        }
        synchronized (this) {
            while (isAlive() && !ready) {
                try {
                    wait();
                } catch (InterruptedException e) {
                    // 다시 본다.
                }
            }
        }
        return looper;
    }

    public boolean quit() {
        Looper mine = getLooper();
        if (mine != null) {
            mine.quit();
            return true;
        }
        return false;
    }

    public boolean quitSafely() {
        return quit();
    }

    public int getThreadId() {
        return (int) getId();
    }
}
