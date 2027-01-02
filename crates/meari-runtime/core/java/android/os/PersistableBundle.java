/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/** 숫자와 글자만 담는 꾸러미. */
public final class PersistableBundle extends BaseBundle implements Cloneable {
    public static final PersistableBundle EMPTY = new PersistableBundle();

    public PersistableBundle() {
    }

    public PersistableBundle(int capacity) {
    }

    public PersistableBundle(PersistableBundle other) {
        map.putAll(other.map);
    }

    public Object clone() {
        return new PersistableBundle(this);
    }
}
