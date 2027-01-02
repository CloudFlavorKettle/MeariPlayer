/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.runtime;

import java.lang.annotation.Annotation;
import java.lang.reflect.Method;
import java.lang.reflect.Type;
import java.lang.reflect.TypeVariable;

/** 런타임이 Rust로 구현한 java.lang.reflect.Method에 덧붙이는 메서드들: 주석과 제네릭 타입. */
public final class MethodMore {
    private MethodMore() {
    }

    public static Annotation getAnnotation(Method m, Class annotationType) {
        return Annotations.find(Annotations.ofMethod(m), annotationType);
    }

    public static boolean isAnnotationPresent(Method m, Class annotationType) {
        return getAnnotation(m, annotationType) != null;
    }

    public static Annotation[] getAnnotations(Method m) {
        return Annotations.visible(Annotations.ofMethod(m));
    }

    public static Annotation[] getDeclaredAnnotations(Method m) {
        return Annotations.visible(Annotations.ofMethod(m));
    }

    public static Annotation getDeclaredAnnotation(Method m, Class annotationType) {
        return getAnnotation(m, annotationType);
    }

    public static Annotation[][] getParameterAnnotations(Method m) {
        return Signatures.parameterAnnotations(m, m.getParameterTypes().length);
    }

    public static Type getGenericReturnType(Method m) {
        Type[] types = Signatures.methodTypesOrNull(m, m.getParameterTypes().length);
        return types == null ? m.getReturnType() : types[0];
    }

    public static Type[] getGenericParameterTypes(Method m) {
        Class<?>[] raw = m.getParameterTypes();
        Type[] types = Signatures.methodTypesOrNull(m, raw.length);
        if (types == null) {
            return raw;
        }
        Type[] found = new Type[raw.length];
        System.arraycopy(types, 1, found, 0, raw.length);
        return found;
    }

    public static Class<?>[] getExceptionTypes(Method m) {
        return Signatures.thrown(m);
    }

    public static Type[] getGenericExceptionTypes(Method m) {
        return Signatures.thrown(m);
    }

    @SuppressWarnings("rawtypes")
    public static TypeVariable[] getTypeParameters(Method m) {
        return Signatures.methodFormals(m);
    }

    /** 주석 타입의 메서드에 적힌 기본값. */
    public static Object getDefaultValue(Method m) {
        Class<?> declaring = m.getDeclaringClass();
        return declaring.isAnnotation()
                ? Annotations.defaultValue(declaring, m.getName(), m.getReturnType()) : null;
    }

    /** 인터페이스에 본문과 함께 적힌 메서드인가. */
    public static boolean isDefault(Method m) {
        int flags = m.getModifiers();
        return m.getDeclaringClass().isInterface()
                && (flags & (java.lang.reflect.Modifier.ABSTRACT | java.lang.reflect.Modifier.STATIC)) == 0;
    }

    public static String toGenericString(Method m) {
        return m.toString();
    }
}
