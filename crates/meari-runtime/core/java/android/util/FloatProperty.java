/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.util;

public abstract class FloatProperty<T> extends Property<T, Float> {
    public FloatProperty(String name) {
        super(Float.class, name);
    }

    public abstract void setValue(T object, float value);

    public final void set(T object, Float value) {
        setValue(object, value.floatValue());
    }
}
