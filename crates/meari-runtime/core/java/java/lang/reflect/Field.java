/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.lang.reflect;

/**
 * 클래스의 필드 하나를 가리키는 것 (Class.getDeclaredFields 등이 준다). 값을 읽고 쓴다.
 * 메아리의 것은 접근 제한(private 등)을 가리지 않고, 필드에 붙은 주석과 제네릭 타입은
 * 알려 주지 못한다. getModifiers는 static인지만 맞다 (나머지는 언제나 public이라고 답한다).
 */
public final class Field {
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

    public int getModifiers() {
        return isStatic ? 9 : 1;
    }

    public boolean isAccessible() {
        return true;
    }

    public void setAccessible(boolean flag) {
    }

    public boolean isSynthetic() {
        return name.indexOf('$') >= 0;
    }

    public boolean isEnumConstant() {
        return false;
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
