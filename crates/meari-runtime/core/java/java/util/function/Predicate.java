/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.util.function;

/** 값 하나를 받아 참·거짓을 내는 것. 람다로 쓴다. */
public interface Predicate<T> {
    boolean test(T t);

    default Predicate<T> and(final Predicate<? super T> other) {
        if (other == null) {
            throw new NullPointerException();
        }
        final Predicate<T> self = this;
        return new Predicate<T>() {
            @Override
            public boolean test(T t) {
                return self.test(t) && other.test(t);
            }
        };
    }

    default Predicate<T> or(final Predicate<? super T> other) {
        if (other == null) {
            throw new NullPointerException();
        }
        final Predicate<T> self = this;
        return new Predicate<T>() {
            @Override
            public boolean test(T t) {
                return self.test(t) || other.test(t);
            }
        };
    }

    default Predicate<T> negate() {
        final Predicate<T> self = this;
        return new Predicate<T>() {
            @Override
            public boolean test(T t) {
                return !self.test(t);
            }
        };
    }

    static <T> Predicate<T> isEqual(final Object target) {
        return new Predicate<T>() {
            @Override
            public boolean test(T t) {
                return target == null ? t == null : target.equals(t);
            }
        };
    }
}
