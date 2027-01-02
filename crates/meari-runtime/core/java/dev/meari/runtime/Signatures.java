/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.runtime;

import java.lang.reflect.GenericArrayType;
import java.lang.reflect.GenericDeclaration;
import java.lang.reflect.ParameterizedType;
import java.lang.reflect.Type;
import java.lang.reflect.TypeVariable;
import java.lang.reflect.WildcardType;
import java.util.ArrayList;
import java.util.Arrays;

/**
 * 제네릭 서명 풀기. 컴파일러는 `List<String>` 같은 타입을 글("Ljava/util/List<Ljava/lang/String;>;")로
 * 적어 두고, 리플렉션(getGenericSuperclass 등)이 그것을 Type 객체들로 돌려준다.
 */
public final class Signatures {
    private final String text;
    private int at;
    /** 타입 변수(T)를 누가 선언했는지 찾기 시작할 곳: Class, Method 또는 Constructor. */
    private final Object scope;

    private Signatures(String text, Object scope) {
        this.text = text;
        this.scope = scope;
    }

    // ---- 바깥에서 쓰는 것 ----

    /** 클래스 서명: [부모, 인터페이스들]. */
    public static Type[] classTypes(Class<?> c, String signature) {
        Signatures p = new Signatures(signature, c);
        p.skipFormals();
        ArrayList<Type> types = new ArrayList<Type>();
        while (p.at < p.text.length()) {
            types.add(p.type());
        }
        return types.toArray(new Type[types.size()]);
    }

    /** 타입 매개변수들 (`<T:Ljava/lang/Object;>`). */
    @SuppressWarnings("rawtypes")
    public static TypeVariable[] formals(GenericDeclaration declaration, String signature) {
        if (signature == null || !signature.startsWith("<")) {
            return new TypeVariable[0];
        }
        Signatures p = new Signatures(signature, declaration);
        ArrayList<TypeVariable> found = new ArrayList<TypeVariable>();
        p.at = 1;
        while (p.text.charAt(p.at) != '>') {
            int colon = p.text.indexOf(':', p.at);
            String name = p.text.substring(p.at, colon);
            p.at = colon;
            // 한도는 나중에(물을 때) 푼다: 한도가 자기 자신을 가리킬 수 있다 (T extends Comparable<T>).
            ArrayList<String> bounds = new ArrayList<String>();
            while (p.text.charAt(p.at) == ':') {
                p.at++;
                // 클래스 쪽 한도가 비어 있을 수 있다 ("T::Ljava/util/List;").
                if (p.text.charAt(p.at) == ':') {
                    continue;
                }
                int start = p.at;
                p.skipType();
                bounds.add(p.text.substring(start, p.at));
            }
            found.add(new Variable(name, declaration, bounds.toArray(new String[bounds.size()])));
        }
        return found.toArray(new TypeVariable[found.size()]);
    }

    public static Type fieldType(Class<?> declaring, String signature) {
        return new Signatures(signature, declaring).type();
    }

    /** 메서드 서명: [돌려주는 타입, 매개변수들]. */
    public static Type[] methodTypes(Object method, String signature) {
        Signatures p = new Signatures(signature, method);
        p.skipFormals();
        ArrayList<Type> types = new ArrayList<Type>();
        types.add(null);
        p.at++; // '('
        while (p.text.charAt(p.at) != ')') {
            types.add(p.type());
        }
        p.at++;
        types.set(0, p.type());
        return types.toArray(new Type[types.size()]);
    }

    // ---- 풀기 ----

    private void skipFormals() {
        if (text.startsWith("<")) {
            int depth = 0;
            do {
                char c = text.charAt(at++);
                if (c == '<') {
                    depth++;
                } else if (c == '>') {
                    depth--;
                }
            } while (depth > 0);
        }
    }

    /** 타입 하나를 풀지 않고 지나간다. */
    private void skipType() {
        char c = text.charAt(at);
        if (c == '[') {
            at++;
            skipType();
        } else if (c == 'T') {
            at = text.indexOf(';', at) + 1;
        } else if (c == 'L') {
            int depth = 0;
            while (true) {
                c = text.charAt(at++);
                if (c == '<') {
                    depth++;
                } else if (c == '>') {
                    depth--;
                } else if (c == ';' && depth == 0) {
                    return;
                }
            }
        } else {
            at++;
        }
    }

    private Type type() {
        char c = text.charAt(at);
        switch (c) {
            case 'L':
                return classType();
            case 'T': {
                int end = text.indexOf(';', at);
                String name = text.substring(at + 1, end);
                at = end + 1;
                return variable(name);
            }
            case '[': {
                at++;
                Type item = type();
                if (item instanceof Class) {
                    return java.lang.reflect.Array.newInstance((Class<?>) item, 0).getClass();
                }
                return new ArrayOf(item);
            }
            default:
                at++;
                return primitive(c);
        }
    }

    private static Class<?> primitive(char c) {
        switch (c) {
            case 'Z': return boolean.class;
            case 'B': return byte.class;
            case 'C': return char.class;
            case 'S': return short.class;
            case 'I': return int.class;
            case 'J': return long.class;
            case 'F': return float.class;
            case 'D': return double.class;
            case 'V': return void.class;
            default: throw new java.lang.reflect.MalformedParameterizedTypeException();
        }
    }

    /** `Lpkg/Outer<args>.Inner<args>;` */
    private Type classType() {
        at++; // 'L'
        StringBuilder name = new StringBuilder();
        Type owner = null;
        Type current = null;
        while (true) {
            char c = text.charAt(at);
            if (c == '<' || c == '.' || c == ';') {
                Class<?> raw = find(name.toString());
                Type[] args = null;
                if (c == '<') {
                    at++;
                    ArrayList<Type> list = new ArrayList<Type>();
                    while (text.charAt(at) != '>') {
                        list.add(argument());
                    }
                    at++;
                    args = list.toArray(new Type[list.size()]);
                    c = text.charAt(at);
                }
                current = args == null && !(owner instanceof ParameterizedType)
                        ? raw : new Parameterized(raw, args == null ? new Type[0] : args, owner);
                at++;
                if (c == ';') {
                    return current;
                }
                // '.': 안쪽 클래스가 이어진다.
                owner = current;
                name.append('$');
            } else {
                name.append(c == '/' ? '.' : c);
                at++;
            }
        }
    }

    private Type argument() {
        char c = text.charAt(at);
        if (c == '*') {
            at++;
            return new Wildcard(new Type[] {Object.class}, new Type[0]);
        }
        if (c == '+') {
            at++;
            return new Wildcard(new Type[] {type()}, new Type[0]);
        }
        if (c == '-') {
            at++;
            return new Wildcard(new Type[] {Object.class}, new Type[] {type()});
        }
        return type();
    }

    private static Class<?> find(String name) {
        try {
            return Class.forName(name);
        } catch (ClassNotFoundException e) {
            throw new TypeNotPresentException(name, e);
        }
    }

    /** 타입 변수: 이름으로, 그것을 선언한 곳(메서드 → 클래스 → 바깥 클래스)을 찾는다. */
    @SuppressWarnings("rawtypes")
    private Type variable(String name) {
        Object where = scope;
        while (where != null) {
            if (where instanceof GenericDeclaration) {
                TypeVariable[] declared = ((GenericDeclaration) where).getTypeParameters();
                for (int i = 0; i < declared.length; i++) {
                    if (declared[i].getName().equals(name)) {
                        return declared[i];
                    }
                }
            }
            if (where instanceof Class) {
                where = ((Class<?>) where).getEnclosingClass();
            } else if (where instanceof java.lang.reflect.Member) {
                where = ((java.lang.reflect.Member) where).getDeclaringClass();
            } else {
                where = null;
            }
        }
        // 선언한 곳을 찾지 못했다 (서명이 줄어든 앱): 이름만 아는 변수.
        return new Variable(name, scope instanceof GenericDeclaration ? (GenericDeclaration) scope : null,
                new String[0]);
    }

    // ---- 타입 객체들 ----

    private static String nameOf(Type type) {
        return type instanceof Class ? ((Class<?>) type).getName() : String.valueOf(type);
    }

    static final class Parameterized implements ParameterizedType {
        private final Class<?> raw;
        private final Type[] args;
        private final Type owner;

        Parameterized(Class<?> raw, Type[] args, Type owner) {
            this.raw = raw;
            this.args = args;
            this.owner = owner != null ? owner : raw.getDeclaringClass();
        }

        public Type[] getActualTypeArguments() {
            return args.clone();
        }

        public Type getOwnerType() {
            return owner;
        }

        public Type getRawType() {
            return raw;
        }

        @Override
        public boolean equals(Object o) {
            if (!(o instanceof ParameterizedType)) {
                return false;
            }
            ParameterizedType other = (ParameterizedType) o;
            Type theirs = other.getOwnerType();
            return raw.equals(other.getRawType())
                    && (owner == null ? theirs == null : owner.equals(theirs))
                    && Arrays.equals(args, other.getActualTypeArguments());
        }

        @Override
        public int hashCode() {
            return raw.hashCode() ^ Arrays.hashCode(args) ^ (owner == null ? 0 : owner.hashCode());
        }

        @Override
        public String toString() {
            StringBuilder text = new StringBuilder(raw.getName());
            if (args.length > 0) {
                text.append('<');
                for (int i = 0; i < args.length; i++) {
                    text.append(i == 0 ? "" : ", ").append(nameOf(args[i]));
                }
                text.append('>');
            }
            return text.toString();
        }
    }

    @SuppressWarnings("rawtypes")
    static final class Variable implements TypeVariable {
        private final String name;
        private final GenericDeclaration declaration;
        /** 한도들의 서명 (풀기 전). */
        private final String[] bounds;

        Variable(String name, GenericDeclaration declaration, String[] bounds) {
            this.name = name;
            this.declaration = declaration;
            this.bounds = bounds;
        }

        public Type[] getBounds() {
            if (bounds.length == 0) {
                return new Type[] {Object.class};
            }
            Type[] found = new Type[bounds.length];
            for (int i = 0; i < bounds.length; i++) {
                found[i] = new Signatures(bounds[i], declaration).type();
            }
            return found;
        }

        public GenericDeclaration getGenericDeclaration() {
            return declaration;
        }

        public String getName() {
            return name;
        }

        @Override
        public boolean equals(Object o) {
            if (!(o instanceof TypeVariable)) {
                return false;
            }
            TypeVariable other = (TypeVariable) o;
            Object theirs = other.getGenericDeclaration();
            return name.equals(other.getName())
                    && (declaration == null ? theirs == null : declaration.equals(theirs));
        }

        @Override
        public int hashCode() {
            return name.hashCode() ^ (declaration == null ? 0 : declaration.hashCode());
        }

        @Override
        public String toString() {
            return name;
        }
    }

    static final class Wildcard implements WildcardType {
        private final Type[] upper;
        private final Type[] lower;

        Wildcard(Type[] upper, Type[] lower) {
            this.upper = upper;
            this.lower = lower;
        }

        public Type[] getUpperBounds() {
            return upper.clone();
        }

        public Type[] getLowerBounds() {
            return lower.clone();
        }

        @Override
        public boolean equals(Object o) {
            return o instanceof WildcardType
                    && Arrays.equals(upper, ((WildcardType) o).getUpperBounds())
                    && Arrays.equals(lower, ((WildcardType) o).getLowerBounds());
        }

        @Override
        public int hashCode() {
            return Arrays.hashCode(upper) ^ Arrays.hashCode(lower);
        }

        @Override
        public String toString() {
            if (lower.length > 0) {
                return "? super " + nameOf(lower[0]);
            }
            if (upper.length == 0 || upper[0] == Object.class) {
                return "?";
            }
            return "? extends " + nameOf(upper[0]);
        }
    }

    static final class ArrayOf implements GenericArrayType {
        private final Type item;

        ArrayOf(Type item) {
            this.item = item;
        }

        public Type getGenericComponentType() {
            return item;
        }

        @Override
        public boolean equals(Object o) {
            return o instanceof GenericArrayType
                    && item.equals(((GenericArrayType) o).getGenericComponentType());
        }

        @Override
        public int hashCode() {
            return item.hashCode();
        }

        @Override
        public String toString() {
            return nameOf(item) + "[]";
        }
    }

    /** 메서드 객체의 것: 서명이 없거나 개수가 맞지 않으면 null. */
    public static Type[] methodTypesOrNull(Object method, int parameters) {
        String signature = Annotations.signature(Annotations.ofMethod(method));
        if (signature == null) {
            return null;
        }
        Type[] types = methodTypes(method, signature);
        return types.length == parameters + 1 ? types : null;
    }

    @SuppressWarnings("rawtypes")
    public static TypeVariable[] methodFormals(GenericDeclaration method) {
        return formals(method, Annotations.signature(Annotations.ofMethod(method)));
    }

    /** 메서드가 던진다고 적은 예외들. */
    public static Class<?>[] thrown(Object method) {
        Annotations.Raw raw = Annotations.system(Annotations.ofMethod(method), "dalvik.annotation.Throws");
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

    /** 매개변수마다의 주석. */
    public static java.lang.annotation.Annotation[][] parameterAnnotations(Object method, int count) {
        Object[] sets = Annotations.ofParameters(method);
        java.lang.annotation.Annotation[][] found = new java.lang.annotation.Annotation[count][];
        // 안쪽 클래스의 생성자처럼 컴파일러가 끼운 매개변수가 있으면 주석은 뒤쪽에 맞춘다.
        int shift = count - sets.length;
        for (int i = 0; i < count; i++) {
            int k = i - shift;
            found[i] = k >= 0 && k < sets.length
                    ? Annotations.visible((Object[]) sets[k]) : new java.lang.annotation.Annotation[0];
        }
        return found;
    }
}
