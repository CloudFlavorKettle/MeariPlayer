/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.runtime;

import java.lang.annotation.Annotation;
import java.lang.annotation.Inherited;
import java.lang.reflect.Array;
import java.lang.reflect.InvocationHandler;
import java.lang.reflect.Method;
import java.lang.reflect.Proxy;
import java.util.ArrayList;
import java.util.HashMap;

/**
 * 클래스·메서드·필드에 붙은 주석을 자바 객체로 내준다. 런타임이 DEX에 적힌 그대로를 Raw로 옮겨
 * 주면, 여기서 주석 인터페이스를 구현한 객체(동적 대리 객체)로 만든다. 제네릭 서명과 안쪽 클래스
 * 정보처럼 런타임만 보는 주석(dalvik.annotation.*)도 여기서 꺼낸다.
 */
public final class Annotations {
    private Annotations() {
    }

    /** DEX에 적힌 주석 하나. */
    public static final class Raw {
        final String typeName;
        final Class<?> type;
        final int visibility;
        final Object[] names;
        final Object[] values;

        Raw(String typeName, Class<?> type, int visibility, Object[] names, Object[] values) {
            this.typeName = typeName;
            this.type = type;
            this.visibility = visibility;
            this.names = names;
            this.values = values;
        }

        Object get(String name) {
            for (int i = 0; i < names.length; i++) {
                if (name.equals(names[i])) {
                    return values[i];
                }
            }
            return null;
        }
    }

    /** 런타임이 부른다. */
    public static Object raw(String typeName, Class<?> type, int visibility, Object[] names,
            Object[] values) {
        return new Raw(typeName, type, visibility, names, values);
    }

    public static native Object[] ofClass(Class<?> c);

    /** Method 또는 Constructor. */
    public static native Object[] ofMethod(Object method);

    /** 매개변수마다의 주석 묶음 (원소는 Object[]). 주석이 하나도 없으면 빈 배열. */
    public static native Object[] ofParameters(Object method);

    public static native Object[] ofField(Class<?> declaring, String name);

    private static final int VISIBILITY_RUNTIME = 1;

    /** 실행 중에 보이는 주석들을 주석 객체로. */
    public static Annotation[] visible(Object[] raws) {
        ArrayList<Annotation> found = new ArrayList<Annotation>();
        for (int i = 0; i < raws.length; i++) {
            Raw raw = (Raw) raws[i];
            if (raw.visibility == VISIBILITY_RUNTIME && raw.type != null && raw.type.isAnnotation()) {
                found.add(proxy(raw));
            }
        }
        return found.toArray(new Annotation[found.size()]);
    }

    @SuppressWarnings("unchecked")
    public static <A extends Annotation> A find(Object[] raws, Class<A> type) {
        if (type == null) {
            throw new NullPointerException("annotationType == null");
        }
        for (int i = 0; i < raws.length; i++) {
            Raw raw = (Raw) raws[i];
            if (raw.visibility == VISIBILITY_RUNTIME && raw.type == type) {
                return (A) proxy(raw);
            }
        }
        return null;
    }

    /** 클래스의 주석: 자기 것과, 부모에게서 물려받는 것(@Inherited). */
    public static Annotation[] ofClassInherited(Class<?> c) {
        Annotation[] own = visible(ofClass(c));
        Class<?> parent = c.getSuperclass();
        if (parent == null || parent == Object.class) {
            return own;
        }
        ArrayList<Annotation> all = new ArrayList<Annotation>();
        for (int i = 0; i < own.length; i++) {
            all.add(own[i]);
        }
        Annotation[] inherited = ofClassInherited(parent);
        for (int i = 0; i < inherited.length; i++) {
            Class<?> type = inherited[i].annotationType();
            if (find(ofClass(type), Inherited.class) == null) {
                continue;
            }
            boolean overridden = false;
            for (int k = 0; k < own.length; k++) {
                if (own[k].annotationType() == type) {
                    overridden = true;
                }
            }
            if (!overridden) {
                all.add(inherited[i]);
            }
        }
        return all.toArray(new Annotation[all.size()]);
    }

    /** 런타임만 보는 주석 (이름은 "dalvik.annotation.Signature" 같은 것). */
    public static Raw system(Object[] raws, String typeName) {
        for (int i = 0; i < raws.length; i++) {
            Raw raw = (Raw) raws[i];
            if (typeName.equals(raw.typeName)) {
                return raw;
            }
        }
        return null;
    }

    /** 제네릭 서명 (없으면 null). DEX에는 여러 토막으로 나뉘어 적혀 있다. */
    public static String signature(Object[] raws) {
        Raw raw = system(raws, "dalvik.annotation.Signature");
        if (raw == null || !(raw.get("value") instanceof Object[])) {
            return null;
        }
        Object[] parts = (Object[]) raw.get("value");
        StringBuilder text = new StringBuilder();
        for (int i = 0; i < parts.length; i++) {
            text.append(parts[i]);
        }
        return text.toString();
    }

    /** 주석 타입의 메서드에 적힌 기본값 (없으면 null). want는 그 메서드가 돌려주는 타입. */
    public static Object defaultValue(Class<?> annotationType, String name, Class<?> want) {
        Raw defaults = system(ofClass(annotationType), "dalvik.annotation.AnnotationDefault");
        if (defaults == null || !(defaults.get("value") instanceof Raw)) {
            return null;
        }
        Object value = ((Raw) defaults.get("value")).get(name);
        return value == null ? null : convert(value, want);
    }

    static Annotation proxy(Raw raw) {
        return (Annotation) Proxy.newProxyInstance(raw.type.getClassLoader(),
                new Class<?>[] {raw.type}, new Handler(raw));
    }

    /** DEX에서 온 값을 주석의 메서드가 돌려줄 타입으로 바꾼다. */
    static Object convert(Object value, Class<?> want) {
        if (want.isArray()) {
            Class<?> item = want.getComponentType();
            Object[] items = value instanceof Object[] ? (Object[]) value : new Object[] {value};
            Object array = Array.newInstance(item, items.length);
            for (int i = 0; i < items.length; i++) {
                Array.set(array, i, convert(items[i], item));
            }
            return array;
        }
        if (value instanceof Raw) {
            Raw raw = (Raw) value;
            return raw.type == null ? null : proxy(raw);
        }
        if (value instanceof Number) {
            Number number = (Number) value;
            if (want == int.class) return Integer.valueOf(number.intValue());
            if (want == long.class) return Long.valueOf(number.longValue());
            if (want == short.class) return Short.valueOf(number.shortValue());
            if (want == byte.class) return Byte.valueOf(number.byteValue());
            if (want == float.class) return Float.valueOf(number.floatValue());
            if (want == double.class) return Double.valueOf(number.doubleValue());
            if (want == char.class) return Character.valueOf((char) number.intValue());
        }
        return value;
    }

    /** 주석 객체의 속: 메서드 이름으로 값을 내준다. */
    static final class Handler implements InvocationHandler {
        private final Raw raw;
        private final HashMap<String, Object> cache = new HashMap<String, Object>();

        Handler(Raw raw) {
            this.raw = raw;
        }

        public Object invoke(Object proxy, Method method, Object[] args) {
            String name = method.getName();
            if (args != null && args.length == 1 && name.equals("equals")) {
                return Boolean.valueOf(same(proxy, args[0]));
            }
            if (name.equals("annotationType")) {
                return raw.type;
            }
            if (name.equals("toString")) {
                return describe();
            }
            if (name.equals("hashCode")) {
                return Integer.valueOf(describe().hashCode());
            }
            return member(name, method.getReturnType());
        }

        private Object member(String name, Class<?> want) {
            Object value = cache.get(name);
            if (value != null) {
                return value;
            }
            Object written = raw.get(name);
            value = written != null ? convert(written, want) : defaultValue(raw.type, name, want);
            if (value == null) {
                throw new java.lang.annotation.IncompleteAnnotationException(
                        (Class) raw.type, name);
            }
            cache.put(name, value);
            return value;
        }

        private boolean same(Object proxy, Object other) {
            if (proxy == other) {
                return true;
            }
            if (!raw.type.isInstance(other)) {
                return false;
            }
            return describe().equals(other.toString());
        }

        private String describe() {
            StringBuilder text = new StringBuilder("@").append(raw.typeName).append('(');
            Method[] methods = raw.type.getDeclaredMethods();
            boolean first = true;
            for (int i = 0; i < methods.length; i++) {
                if (methods[i].getParameterTypes().length != 0) {
                    continue;
                }
                if (!first) {
                    text.append(", ");
                }
                first = false;
                Object value = member(methods[i].getName(), methods[i].getReturnType());
                text.append(methods[i].getName()).append('=');
                if (value instanceof Object[]) {
                    text.append(java.util.Arrays.toString((Object[]) value));
                } else if (value.getClass().isArray()) {
                    int n = Array.getLength(value);
                    text.append('[');
                    for (int k = 0; k < n; k++) {
                        text.append(k == 0 ? "" : ", ").append(Array.get(value, k));
                    }
                    text.append(']');
                } else {
                    text.append(value);
                }
            }
            return text.append(')').toString();
        }
    }
}
