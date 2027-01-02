/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.lang.ref;

/**
 * 객체를 "살려 두지 않으면서" 가리키는 것. 가리키는 객체는 자바 필드가 아니라 런타임이 따로
 * 쥐고, 쓰레기 수집은 그것을 따라가지 않는다: 다른 데서 닿지 않는 객체이면 수집이 이 참조를
 * 비우고, 줄(ReferenceQueue)이 있으면 거기에 세운다.
 */
public abstract class Reference<T> {
    /** 다 쓰면 알려 줄 줄. 줄에 선 뒤에는 null. */
    ReferenceQueue<? super T> queue;
    /** 줄 안에서 다음 것. */
    Reference<?> queueNext;
    boolean enqueued;

    Reference() {
    }

    Reference(T referent, ReferenceQueue<? super T> queue) {
        nSet(referent);
        this.queue = queue;
    }

    private native void nSet(Object referent);

    private native Object nGet();

    private static native Reference[] nTakeCleared(int limit);

    /** 수집이 비운 참조들을 저마다의 줄에 세운다. 줄을 들여다볼 때마다 부른다. */
    static void dispatchCleared() {
        while (true) {
            Reference[] cleared = nTakeCleared(256);
            if (cleared.length == 0) {
                return;
            }
            for (int i = 0; i < cleared.length; i++) {
                cleared[i].enqueueInternal();
            }
        }
    }

    @SuppressWarnings("unchecked")
    public T get() {
        return (T) nGet();
    }

    public void clear() {
        nSet(null);
    }

    public boolean isEnqueued() {
        dispatchCleared();
        return enqueued;
    }

    /** 줄에 세운다. 줄이 없거나 이미 섰으면 false. */
    public boolean enqueue() {
        dispatchCleared();
        return enqueueInternal();
    }

    @SuppressWarnings("unchecked")
    final boolean enqueueInternal() {
        ReferenceQueue<Object> target = (ReferenceQueue<Object>) queue;
        if (target == null || enqueued) {
            return false;
        }
        queue = null;
        enqueued = true;
        target.add(this);
        return true;
    }
}
