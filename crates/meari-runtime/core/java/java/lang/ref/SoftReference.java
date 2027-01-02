/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.lang.ref;

/**
 * 무른 참조: 메모리가 모자랄 때에만 비워지는 참조. 메아리에는 메모리 한도가 없어서 비워지는
 * 일이 없다 (앱이 clear하기 전까지 객체를 그대로 쥔다).
 */
public class SoftReference<T> extends Reference<T> {
    private T held;

    public SoftReference(T referent) {
        super(referent, null);
        held = referent;
    }

    public SoftReference(T referent, ReferenceQueue<? super T> queue) {
        super(referent, queue);
        held = referent;
    }

    @Override
    public T get() {
        return held;
    }

    @Override
    public void clear() {
        held = null;
        super.clear();
    }
}
