/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

import java.util.ArrayList;

/**
 * 쪽지를 차례로 꺼내 처리하는 줄. main 스레드의 줄은 런타임이 돌린다 (창이 차례를 줄 때). 다른
 * 스레드는 `prepare()`로 자기 줄을 만들고 `loop()`에서 쪽지를 기다리며 돈다: 그 줄은 자바로 된
 * 목록이고, 쪽지가 없으면 스레드가 잠든다.
 */
public final class Looper {
    private static final Looper MAIN = new Looper(null);
    private static final ThreadLocal<Looper> LOCAL = new ThreadLocal<Looper>();

    /** main이 아닌 줄의 쪽지들 (처리할 때가 이른 것부터). */
    private final ArrayList<Message> queue = new ArrayList<Message>();
    private final Thread thread;
    private final MessageQueue messageQueue = new MessageQueue(this);
    private boolean quit;

    private Looper(Thread thread) {
        this.thread = thread;
    }

    public static Looper getMainLooper() {
        return MAIN;
    }

    /** 지금 스레드의 줄. 줄을 만들지 않은 스레드에는 없다. */
    public static Looper myLooper() {
        return dev.meari.android.Host.onMainThread() ? MAIN : LOCAL.get();
    }

    public static MessageQueue myQueue() {
        Looper mine = myLooper();
        return mine == null ? null : mine.messageQueue;
    }

    public static void prepare() {
        if (dev.meari.android.Host.onMainThread()) {
            return;
        }
        if (LOCAL.get() != null) {
            throw new RuntimeException("Only one Looper may be created per thread");
        }
        LOCAL.set(new Looper(Thread.currentThread()));
    }

    public static void prepareMainLooper() {
    }

    /** 이 스레드의 줄을 돌린다: `quit()`이 불릴 때까지 돌아오지 않는다. */
    public static void loop() {
        Looper mine = myLooper();
        if (mine == null) {
            throw new RuntimeException("No Looper; Looper.prepare() wasn't called on this thread.");
        }
        if (mine == MAIN) {
            // main의 줄은 런타임이 돌린다. 여기서 멈춰 있을 수 없으니 그냥 돌아간다.
            dev.meari.android.Host.notice("Looper.loop (main 스레드의 줄은 런타임이 돌림)");
            return;
        }
        while (true) {
            Message next = mine.take();
            if (next == null) {
                return;
            }
            next.target.dispatchMessage(next);
        }
    }

    /** 처리할 때가 된 쪽지를 꺼낸다. 없으면 기다린다. 줄이 끝났으면 null. */
    private Message take() {
        synchronized (queue) {
            while (true) {
                if (quit) {
                    return null;
                }
                try {
                    if (queue.isEmpty()) {
                        queue.wait();
                        continue;
                    }
                    Message first = queue.get(0);
                    long delay = first.when - SystemClock.uptimeMillis();
                    if (delay <= 0) {
                        queue.remove(0);
                        return first;
                    }
                    queue.wait(delay);
                } catch (InterruptedException e) {
                    // 다시 본다.
                }
            }
        }
    }

    void enqueue(Message message) {
        synchronized (queue) {
            if (quit) {
                return;
            }
            int at = queue.size();
            while (at > 0 && queue.get(at - 1).when > message.when) {
                at--;
            }
            queue.add(at, message);
            queue.notifyAll();
        }
    }

    /** how: 0 what(과 token)이 같은 것, 1 callback(과 token)이 같은 것, 2 token이 같은 것 (null이면 모두). */
    void remove(Handler handler, int what, Object token, Runnable callback, int how) {
        synchronized (queue) {
            for (int i = queue.size() - 1; i >= 0; i--) {
                Message m = queue.get(i);
                if (m.target != handler) {
                    continue;
                }
                boolean match;
                if (how == 0) {
                    match = m.callback == null && m.what == what && (token == null || m.obj == token);
                } else if (how == 1) {
                    match = m.callback == callback && (token == null || m.obj == token);
                } else {
                    match = token == null || m.obj == token;
                }
                if (match) {
                    queue.remove(i);
                }
            }
        }
    }

    boolean has(Handler handler, int what) {
        synchronized (queue) {
            for (int i = 0; i < queue.size(); i++) {
                Message m = queue.get(i);
                if (m.target == handler && m.callback == null && m.what == what) {
                    return true;
                }
            }
        }
        return false;
    }

    boolean idle() {
        synchronized (queue) {
            return queue.isEmpty();
        }
    }

    public void quit() {
        if (this == MAIN) {
            throw new IllegalStateException("Main thread not allowed to quit.");
        }
        synchronized (queue) {
            quit = true;
            queue.clear();
            queue.notifyAll();
        }
    }

    public void quitSafely() {
        quit();
    }

    public Thread getThread() {
        if (this == MAIN) {
            return dev.meari.android.Host.onMainThread() ? Thread.currentThread() : null;
        }
        return thread;
    }

    public MessageQueue getQueue() {
        return messageQueue;
    }

    public boolean isCurrentThread() {
        return myLooper() == this;
    }

    @Override
    public String toString() {
        return "Looper (" + (this == MAIN ? "main" : thread.getName()) + ")";
    }
}
