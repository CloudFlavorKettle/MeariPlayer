/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.lang.ref;

/**
 * 비워진 참조들이 서는 줄. 수집이 비운 참조는 누가 줄을 들여다볼 때(poll·remove) 줄에 선다.
 */
public class ReferenceQueue<T> {
    /** 기다리는 동안 수집이 비운 것이 있는지 다시 보는 간격 (밀리초). */
    private static final long RECHECK_MILLIS = 50;

    private Reference<?> head;
    private Reference<?> tail;

    public ReferenceQueue() {
    }

    synchronized void add(Reference<?> reference) {
        reference.queueNext = null;
        if (tail == null) {
            head = reference;
        } else {
            tail.queueNext = reference;
        }
        tail = reference;
        notifyAll();
    }

    /** 줄의 맨 앞 것을 꺼낸다. 없으면 null. */
    @SuppressWarnings("unchecked")
    public Reference<? extends T> poll() {
        Reference.dispatchCleared();
        synchronized (this) {
            Reference<?> first = head;
            if (first == null) {
                return null;
            }
            head = first.queueNext;
            if (head == null) {
                tail = null;
            }
            first.queueNext = null;
            first.enqueued = false;
            return (Reference<? extends T>) first;
        }
    }

    /** 줄에 무엇이 설 때까지 기다렸다가 꺼낸다. */
    public Reference<? extends T> remove() throws InterruptedException {
        return remove(0);
    }

    /** timeoutMillis 동안(0이면 끝없이) 기다렸다가 꺼낸다. 시간이 다 되면 null. */
    public Reference<? extends T> remove(long timeoutMillis) throws InterruptedException {
        if (timeoutMillis < 0) {
            throw new IllegalArgumentException("timeout < 0: " + timeoutMillis);
        }
        long waited = 0;
        while (true) {
            Reference<? extends T> found = poll();
            if (found != null) {
                return found;
            }
            long step = RECHECK_MILLIS;
            if (timeoutMillis != 0) {
                if (waited >= timeoutMillis) {
                    return null;
                }
                step = Math.min(step, timeoutMillis - waited);
            }
            synchronized (this) {
                if (head == null) {
                    wait(step);
                }
            }
            waited += step;
        }
    }
}
