/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.lang.reflect;

/**
 * 클래스의 필드 하나를 가리키는 것 (Class.getDeclaredFields 등이 준다). 값을 읽고 쓴다.
 * 메아리의 것은 접근 제한(private 등)을 가리지 않고 (읽고 쓰기는 언제나 된다), 필드에 붙은
 * 주석과 제네릭 타입은 알려 주지 못한다.
 */
public final class Field extends AccessibleObject implements Member {
    private final Class<?> declaringClass;
    private final String name;
    /** 필드의 타입 (`I`, `Ljava/lang/String;` 같은 모양). */
    private final String descriptor;
    private final boolean isStatic;

    private Field(Class<?> declaringClass, String name, String descriptor, boolean isStatic) {
        this.declaringClass = declaringClass;
        this.name = name;
        this.descriptor = descriptor;
        this.isStatic = isStatic;
    }

    private native Object nGet(Object target);

    private native void nSet(Object target, Object value);

    private native Class<?> nType();

    public String getName() {
        return name;
    }

    public Class<?> getDeclaringClass() {
        return declaringClass;
    }

    public Class<?> getType() {
        return nType();
    }

    private native int nModifiers();

    public int getModifiers() {
        return nModifiers();
    }

    public boolean isAccessible() {
        return true;
    }

    public void setAccessible(boolean flag) {
    }

    public boolean isSynthetic() {
        return (nFlags() & 0x1000) != 0;
    }

    public boolean isEnumConstant() {
        return (nFlags() & 0x4000) != 0;
    }

    /** DEX에 적힌 표시 그대로 (합성·enum 표시 포함). */
    private native int nFlags();

    // ---- 주석과 제네릭 타입 ----

    @Override
    public <T extends java.lang.annotation.Annotation> T getAnnotation(Class<T> annotationType) {
        return dev.meari.runtime.Annotations.find(
                dev.meari.runtime.Annotations.ofField(declaringClass, name), annotationType);
    }

    @Override
    public java.lang.annotation.Annotation[] getDeclaredAnnotations() {
        return dev.meari.runtime.Annotations.visible(
                dev.meari.runtime.Annotations.ofField(declaringClass, name));
    }

    /** 제네릭까지 적힌 타입 (`List<String>`). 적혀 있지 않으면 getType()과 같다. */
    public Type getGenericType() {
        String signature = dev.meari.runtime.Annotations.signature(
                dev.meari.runtime.Annotations.ofField(declaringClass, name));
        return signature == null ? getType()
                : dev.meari.runtime.Signatures.fieldType(declaringClass, signature);
    }

    public String toGenericString() {
        return toString();
    }

    public Object get(Object object) throws IllegalAccessException {
        return nGet(object);
    }

    public int getInt(Object object) throws IllegalAccessException {
        Object value = nGet(object);
        if (value instanceof Character) {
            return ((Character) value).charValue();
        }
        return ((Number) number(value)).intValue();
    }

    public long getLong(Object object) throws IllegalAccessException {
        Object value = nGet(object);
        if (value instanceof Character) {
            return ((Character) value).charValue();
        }
        return ((Number) number(value)).longValue();
    }

    public float getFloat(Object object) throws IllegalAccessException {
        return ((Number) number(nGet(object))).floatValue();
    }

    public double getDouble(Object object) throws IllegalAccessException {
        return ((Number) number(nGet(object))).doubleValue();
    }

    public short getShort(Object object) throws IllegalAccessException {
        return ((Number) number(nGet(object))).shortValue();
    }

    public byte getByte(Object object) throws IllegalAccessException {
        return ((Number) number(nGet(object))).byteValue();
    }

    public boolean getBoolean(Object object) throws IllegalAccessException {
        Object value = nGet(object);
        if (!(value instanceof Boolean)) {
            throw new IllegalArgumentException("Not a boolean field: " + name);
        }
        return ((Boolean) value).booleanValue();
    }

    public char getChar(Object object) throws IllegalAccessException {
        Object value = nGet(object);
        if (!(value instanceof Character)) {
            throw new IllegalArgumentException("Not a char field: " + name);
        }
        return ((Character) value).charValue();
    }

    private Object number(Object value) {
        if (!(value instanceof Number)) {
            throw new IllegalArgumentException("Not a primitive number field: " + name);
        }
        return value;
    }

    public void set(Object object, Object value) throws IllegalAccessException {
        nSet(object, value);
    }

    public void setInt(Object object, int value) throws IllegalAccessException {
        nSet(object, Integer.valueOf(value));
    }

    public void setLong(Object object, long value) throws IllegalAccessException {
        nSet(object, Long.valueOf(value));
    }

    public void setFloat(Object object, float value) throws IllegalAccessException {
        nSet(object, Float.valueOf(value));
    }

    public void setDouble(Object object, double value) throws IllegalAccessException {
        nSet(object, Double.valueOf(value));
    }

    public void setBoolean(Object object, boolean value) throws IllegalAccessException {
        nSet(object, Boolean.valueOf(value));
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Field && ((Field) other).declaringClass == declaringClass
                && ((Field) other).name.equals(name);
    }

    @Override
    public int hashCode() {
        return declaringClass.getName().hashCode() ^ name.hashCode();
    }

    @Override
    public String toString() {
        return (isStatic ? "public static " : "public ") + declaringClass.getName() + "." + name;
    }
}
