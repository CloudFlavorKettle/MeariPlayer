/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.lang.ref;

/**
 * 치워지기 전에 finalize()를 불러 줄 객체를 붙들어 두는 참조. 메아리는 finalize()를 부르지
 * 않으므로 하는 일이 없다: 가져온 옛 부품들이 이 이름을 가리키기 때문에 모양만 있다.
 */
public final class FinalizerReference<T> extends Reference<T> {
    public static final ReferenceQueue<Object> queue = new ReferenceQueue<Object>();

    public FinalizerReference(T referent, ReferenceQueue<? super T> queue) {
        super(referent, queue);
    }

    public static void add(Object referent) {
    }

    public static void remove(FinalizerReference<?> reference) {
    }

    public static void finalizeAllEnqueued(long timeout) throws InterruptedException {
    }
}
