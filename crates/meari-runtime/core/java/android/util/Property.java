/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.util;

/** 객체의 값 하나를 이름으로 읽고 쓰는 길. */
public abstract class Property<T, V> {
    private final String name;
    private final Class<V> type;

    public Property(Class<V> type, String name) {
        this.name = name;
        this.type = type;
    }

    public boolean isReadOnly() {
        return false;
    }

    public void set(T object, V value) {
        throw new UnsupportedOperationException("Property " + getName() + " is read-only");
    }

    public abstract V get(T object);

    public String getName() {
        return name;
    }

    public Class<V> getType() {
        return type;
    }
}
