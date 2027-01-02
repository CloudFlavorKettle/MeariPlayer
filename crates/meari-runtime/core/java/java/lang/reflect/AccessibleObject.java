/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.lang.reflect;

import java.lang.annotation.Annotation;

/**
 * 필드·메서드·생성자의 공통 부모. 메아리의 리플렉션은 접근 제한(private 등)을 가리지 않으므로
 * "접근할 수 있게 하기"는 받기만 한다.
 */
public class AccessibleObject implements AnnotatedElement {
    protected AccessibleObject() {
    }

    public static void setAccessible(AccessibleObject[] objects, boolean flag) {
    }

    public boolean isAccessible() {
        return true;
    }

    public void setAccessible(boolean flag) {
    }

    public boolean isAnnotationPresent(Class<? extends Annotation> annotationType) {
        return getAnnotation(annotationType) != null;
    }

    public <T extends Annotation> T getAnnotation(Class<T> annotationType) {
        return null;
    }

    public Annotation[] getAnnotations() {
        return getDeclaredAnnotations();
    }

    public Annotation[] getDeclaredAnnotations() {
        return new Annotation[0];
    }
}
