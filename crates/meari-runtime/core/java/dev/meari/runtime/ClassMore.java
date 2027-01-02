/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.runtime;

import java.lang.annotation.Annotation;
import java.lang.reflect.Constructor;
import java.lang.reflect.Method;
import java.lang.reflect.Type;
import java.lang.reflect.TypeVariable;
import java.util.ArrayList;

/**
 * 런타임이 Rust로 구현한 java.lang.Class에 덧붙이는 메서드들 (`Runtime::graft`): 주석, 제네릭
 * 타입, 바깥·안쪽 클래스. 밑의 자료는 DEX에 주석의 모양으로 적혀 있다. 코드를 줄인 앱(R8)은 그
 * 자료를 지우기도 하는데, 그러면 제네릭 타입은 그냥 클래스로, 바깥 클래스는 이름으로 어림한다.
 */
public final class ClassMore {
    private ClassMore() {
    }

    public static Annotation getAnnotation(Class<?> c, Class annotationType) {
        if (annotationType == null) {
            throw new NullPointerException("annotationType == null");
        }
        Annotation[] all = Annotations.ofClassInherited(c);
        for (int i = 0; i < all.length; i++) {
            if (all[i].annotationType() == annotationType) {
                return all[i];
            }
        }
        return null;
    }

    public static boolean isAnnotationPresent(Class<?> c, Class annotationType) {
        return getAnnotation(c, annotationType) != null;
    }

    public static Annotation[] getAnnotations(Class<?> c) {
        return Annotations.ofClassInherited(c);
    }

    public static Annotation[] getDeclaredAnnotations(Class<?> c) {
        return Annotations.visible(Annotations.ofClass(c));
    }

    public static Annotation getDeclaredAnnotation(Class<?> c, Class annotationType) {
        return Annotations.find(Annotations.ofClass(c), annotationType);
    }

    private static Type[] generic(Class<?> c) {
        String signature = Annotations.signature(Annotations.ofClass(c));
        return signature == null ? null : Signatures.classTypes(c, signature);
    }

    public static Type getGenericSuperclass(Class<?> c) {
        Class<?> parent = c.getSuperclass();
        if (parent == null) {
            return null;
        }
        Type[] types = generic(c);
        // 인터페이스의 서명은 부모 자리에 Object를 적는다.
        return types == null || types.length == 0 || c.isInterface() ? parent : types[0];
    }

    public static Type[] getGenericInterfaces(Class<?> c) {
        Class<?>[] raw = c.getInterfaces();
        Type[] types = generic(c);
        if (types == null || types.length != raw.length + 1) {
            return raw;
        }
        Type[] found = new Type[raw.length];
        System.arraycopy(types, 1, found, 0, raw.length);
        return found;
    }

    @SuppressWarnings("rawtypes")
    public static TypeVariable[] getTypeParameters(Class<?> c) {
        return Signatures.formals(c, Annotations.signature(Annotations.ofClass(c)));
    }

    /** 이 클래스를 감싼 클래스. 자료가 없으면 이름("바깥$안")으로 찾는다. */
    public static Class<?> getEnclosingClass(Class<?> c) {
        Object[] raws = Annotations.ofClass(c);
        Annotations.Raw raw = Annotations.system(raws, "dalvik.annotation.EnclosingClass");
        if (raw != null && raw.get("value") instanceof Class) {
            return (Class<?>) raw.get("value");
        }
        raw = Annotations.system(raws, "dalvik.annotation.EnclosingMethod");
        if (raw != null) {
            Object method = raw.get("value");
            if (method instanceof Method) {
                return ((Method) method).getDeclaringClass();
            }
            if (method instanceof Constructor) {
                return ((Constructor<?>) method).getDeclaringClass();
            }
        }
        if (c.isArray() || c.isPrimitive()) {
            return null;
        }
        String name = c.getName();
        int cut = name.lastIndexOf('$');
        if (cut <= 0) {
            return null;
        }
        try {
            return Class.forName(name.substring(0, cut));
        } catch (ClassNotFoundException e) {
            return null;
        } catch (LinkageError e) {
            return null;
        }
    }

    /** 이 클래스를 멤버로 선언한 클래스 (이름 없는 클래스와 메서드 안의 클래스는 null). */
    public static Class<?> getDeclaringClass(Class<?> c) {
        if (c.isAnonymousClass() || getEnclosingMethod(c) != null || getEnclosingConstructor(c) != null) {
            return null;
        }
        return getEnclosingClass(c);
    }

    public static Method getEnclosingMethod(Class<?> c) {
        Annotations.Raw raw = Annotations.system(Annotations.ofClass(c), "dalvik.annotation.EnclosingMethod");
        return raw != null && raw.get("value") instanceof Method ? (Method) raw.get("value") : null;
    }

    public static Constructor<?> getEnclosingConstructor(Class<?> c) {
        Annotations.Raw raw = Annotations.system(Annotations.ofClass(c), "dalvik.annotation.EnclosingMethod");
        return raw != null && raw.get("value") instanceof Constructor
                ? (Constructor<?>) raw.get("value") : null;
    }

    /** 이 클래스 안에 선언된 클래스들. 자료(MemberClasses)가 없으면 빈 배열이다. */
    public static Class<?>[] getDeclaredClasses(Class<?> c) {
        Annotations.Raw raw = Annotations.system(Annotations.ofClass(c), "dalvik.annotation.MemberClasses");
        if (raw == null || !(raw.get("value") instanceof Object[])) {
            return new Class<?>[0];
        }
        Object[] values = (Object[]) raw.get("value");
        ArrayList<Class<?>> found = new ArrayList<Class<?>>();
        for (int i = 0; i < values.length; i++) {
            if (values[i] instanceof Class) {
                found.add((Class<?>) values[i]);
            }
        }
        return found.toArray(new Class<?>[found.size()]);
    }

    public static Class<?>[] getClasses(Class<?> c) {
        ArrayList<Class<?>> found = new ArrayList<Class<?>>();
        for (Class<?> at = c; at != null; at = at.getSuperclass()) {
            Class<?>[] declared = getDeclaredClasses(at);
            for (int i = 0; i < declared.length; i++) {
                if (java.lang.reflect.Modifier.isPublic(declared[i].getModifiers())) {
                    found.add(declared[i]);
                }
            }
        }
        return found.toArray(new Class<?>[found.size()]);
    }

    public static Object[] getSigners(Class<?> c) {
        return null;
    }

    public static String toGenericString(Class<?> c) {
        return c.toString();
    }

    public static String getTypeName(Class<?> c) {
        if (c.isArray()) {
            return getTypeName(c.getComponentType()) + "[]";
        }
        return c.getName();
    }

    /** enum의 상수들 (enum이 아니면 null). */
    public static Object[] getEnumConstants(Class<?> c) {
        if (!c.isEnum()) {
            return null;
        }
        try {
            return (Object[]) c.getMethod("values").invoke(null);
        } catch (Exception e) {
            return null;
        }
    }
}
