/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package sun.misc;

import java.lang.reflect.Field;

/**
 * 객체의 필드와 배열의 칸을 자리 번호로 읽고 쓰는 것. java.util.concurrent가 이 위에 지어져 있다.
 * 실제 일은 런타임(lowlevel.rs)이 한다. 자리 번호는 메아리만의 것이다: 객체는 필드의 번호,
 * 배열은 칸의 번호. 메모리 주소를 다루는 메서드들은 없다.
 */
public final class Unsafe {
    private static final Unsafe THE_ONE = new Unsafe();
    /** 다른 자바에서의 이름. 이 필드를 리플렉션으로 꺼내 쓰는 라이브러리가 있다. */
    private static final Unsafe theUnsafe = THE_ONE;

    private Unsafe() {
    }

    public static Unsafe getUnsafe() {
        return THE_ONE;
    }

    public native long objectFieldOffset(Field field);

    public int arrayBaseOffset(Class clazz) {
        if (!clazz.isArray()) {
            throw new IllegalArgumentException("Valid for array classes only: " + clazz);
        }
        return 0;
    }

    public int arrayIndexScale(Class clazz) {
        if (!clazz.isArray()) {
            throw new IllegalArgumentException("Valid for array classes only: " + clazz);
        }
        return 1;
    }

    public native boolean compareAndSwapInt(Object obj, long offset, int expected, int value);

    public native boolean compareAndSwapLong(Object obj, long offset, long expected, long value);

    public native boolean compareAndSwapObject(Object obj, long offset, Object expected,
            Object value);

    public native int getInt(Object obj, long offset);

    public native int getIntVolatile(Object obj, long offset);

    public native void putInt(Object obj, long offset, int value);

    public native void putIntVolatile(Object obj, long offset, int value);

    public native void putOrderedInt(Object obj, long offset, int value);

    public native long getLong(Object obj, long offset);

    public native long getLongVolatile(Object obj, long offset);

    public native void putLong(Object obj, long offset, long value);

    public native void putLongVolatile(Object obj, long offset, long value);

    public native void putOrderedLong(Object obj, long offset, long value);

    public native Object getObject(Object obj, long offset);

    public native Object getObjectVolatile(Object obj, long offset);

    public native void putObject(Object obj, long offset, Object value);

    public native void putObjectVolatile(Object obj, long offset, Object value);

    public native void putOrderedObject(Object obj, long offset, Object value);

    /**
     * 지금 스레드를 멈춰 둔다: 누가 unpark해 주거나, 시간이 다 되거나, 가로막힐(interrupt) 때까지.
     * absolute이면 time은 깨어날 시각(밀리초), 아니면 기다릴 길이(나노초. 0이면 끝없이).
     */
    public void park(boolean absolute, long time) {
        if (absolute) {
            Thread.currentThread().parkUntil(time);
        } else {
            Thread.currentThread().parkFor(time);
        }
    }

    public void unpark(Object obj) {
        if (obj instanceof Thread) {
            ((Thread) obj).unpark();
        } else {
            throw new IllegalArgumentException("valid for Threads only");
        }
    }

    /** 생성자를 부르지 않고 객체를 만든다. */
    public native Object allocateInstance(Class<?> c);

    /** 읽고 나서 바꾸기·더하기: 돌려주는 것은 바꾸기 전의 값이다. */
    public native int getAndSetInt(Object obj, long offset, int newValue);

    public native long getAndSetLong(Object obj, long offset, long newValue);

    public native Object getAndSetObject(Object obj, long offset, Object newValue);

    public native int getAndAddInt(Object obj, long offset, int delta);

    public native long getAndAddLong(Object obj, long offset, long delta);
}
