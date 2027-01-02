/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util.function;

/** 값 하나를 받아 값 하나를 내는 것. 람다로 쓴다. */
public interface Function<T, R> {
    R apply(T t);

    /** before를 먼저 하고 그 결과에 이것을 한다. */
    default <V> Function<V, R> compose(final Function<? super V, ? extends T> before) {
        if (before == null) {
            throw new NullPointerException();
        }
        final Function<T, R> self = this;
        return new Function<V, R>() {
            @Override
            public R apply(V v) {
                return self.apply(before.apply(v));
            }
        };
    }

    /** 이것을 먼저 하고 그 결과에 after를 한다. */
    default <V> Function<T, V> andThen(final Function<? super R, ? extends V> after) {
        if (after == null) {
            throw new NullPointerException();
        }
        final Function<T, R> self = this;
        return new Function<T, V>() {
            @Override
            public V apply(T t) {
                return after.apply(self.apply(t));
            }
        };
    }

    /** 받은 것을 그대로 내는 것. */
    static <T> Function<T, T> identity() {
        return new Function<T, T>() {
            @Override
            public T apply(T t) {
                return t;
            }
        };
    }
}
