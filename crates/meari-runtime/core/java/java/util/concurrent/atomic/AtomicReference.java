/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 *
 * AOSP의 AtomicReference는 sun.misc.Unsafe(기계어로 메모리를 직접 다루는 부품)에
 * 기대므로 가져오지 않고, 공개된 API 설명에 맞춰 새로 썼다. 메서드마다 잠금을 써서
 * 같은 동작을 낸다.
 */
package java.util.concurrent.atomic;

/**
 * 여러 스레드가 한꺼번에 바꿔도 안전한 객체 참조.
 */
public class AtomicReference<V> implements java.io.Serializable {
    private static final long serialVersionUID = -1848883965231344442L;

    private V value;

    public AtomicReference() {
    }

    public AtomicReference(V initialValue) {
        value = initialValue;
    }

    public final synchronized V get() {
        return value;
    }

    public final synchronized void set(V newValue) {
        value = newValue;
    }

    public final synchronized void lazySet(V newValue) {
        value = newValue;
    }

    /** 지금 값이 expect와 같은 객체일 때만 update로 바꾼다. 바꿨으면 true. */
    public final synchronized boolean compareAndSet(V expect, V update) {
        if (value != expect) {
            return false;
        }
        value = update;
        return true;
    }

    public final boolean weakCompareAndSet(V expect, V update) {
        return compareAndSet(expect, update);
    }

    public final synchronized V getAndSet(V newValue) {
        V old = value;
        value = newValue;
        return old;
    }

    @Override
    public String toString() {
        return String.valueOf(get());
    }
}
