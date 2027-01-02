/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.runtime;

import java.lang.annotation.Annotation;
import java.lang.reflect.Constructor;
import java.lang.reflect.Type;
import java.lang.reflect.TypeVariable;

/** 런타임이 Rust로 구현한 java.lang.reflect.Constructor에 덧붙이는 메서드들. */
public final class ConstructorMore {
    private ConstructorMore() {
    }

    public static Annotation getAnnotation(Constructor<?> c, Class annotationType) {
        return Annotations.find(Annotations.ofMethod(c), annotationType);
    }

    public static boolean isAnnotationPresent(Constructor<?> c, Class annotationType) {
        return getAnnotation(c, annotationType) != null;
    }

    public static Annotation[] getAnnotations(Constructor<?> c) {
        return Annotations.visible(Annotations.ofMethod(c));
    }

    public static Annotation[] getDeclaredAnnotations(Constructor<?> c) {
        return Annotations.visible(Annotations.ofMethod(c));
    }

    public static Annotation[][] getParameterAnnotations(Constructor<?> c) {
        return Signatures.parameterAnnotations(c, c.getParameterTypes().length);
    }

    public static Type[] getGenericParameterTypes(Constructor<?> c) {
        Class<?>[] raw = c.getParameterTypes();
        Type[] types = Signatures.methodTypesOrNull(c, raw.length);
        if (types == null) {
            return raw;
        }
        Type[] found = new Type[raw.length];
        System.arraycopy(types, 1, found, 0, raw.length);
        return found;
    }

    public static Class<?>[] getExceptionTypes(Constructor<?> c) {
        return Signatures.thrown(c);
    }

    public static Type[] getGenericExceptionTypes(Constructor<?> c) {
        return Signatures.thrown(c);
    }

    @SuppressWarnings("rawtypes")
    public static TypeVariable[] getTypeParameters(Constructor<?> c) {
        return Signatures.formals(c, Annotations.signature(Annotations.ofMethod(c)));
    }

    public static String toGenericString(Constructor<?> c) {
        return c.toString();
    }
}
