/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.lang;

/** 값이 없음을 나타내는 자리 표시 클래스. 객체를 만들 수 없다. */
public final class Void {
    /** `void` 형을 나타내는 Class. */
    @SuppressWarnings("unchecked")
    public static final Class<Void> TYPE = lookupType();

    private Void() {
    }

    /** 돌려주는 것이 없는 메서드의 "돌려주는 형"이 void다. */
    private static Class<Void> lookupType() {
        try {
            return (Class<Void>) Void.class.getDeclaredMethod("nothing").getReturnType();
        } catch (Exception e) {
            throw new AssertionError(e);
        }
    }

    private static void nothing() {
    }
}
