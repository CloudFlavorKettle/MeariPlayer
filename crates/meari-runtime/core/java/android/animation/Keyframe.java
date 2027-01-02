/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.animation;

/** 움직임의 한 시점(0~1)과 그때의 값. */
public abstract class Keyframe implements Cloneable {
    float fraction;
    Object value;
    boolean hasValue;
    Class type;
    private TimeInterpolator interpolator;

    private static final class Plain extends Keyframe {
        @Override
        public Keyframe clone() {
            Plain copy = new Plain();
            copy.fraction = fraction;
            copy.value = value;
            copy.hasValue = hasValue;
            copy.type = type;
            copy.setInterpolator(getInterpolator());
            return copy;
        }
    }

    private static Keyframe make(float fraction, Object value, boolean has, Class type) {
        Plain made = new Plain();
        made.fraction = fraction;
        made.value = value;
        made.hasValue = has;
        made.type = type;
        return made;
    }

    public static Keyframe ofInt(float fraction, int value) {
        return make(fraction, Integer.valueOf(value), true, int.class);
    }

    public static Keyframe ofInt(float fraction) {
        return make(fraction, null, false, int.class);
    }

    public static Keyframe ofFloat(float fraction, float value) {
        return make(fraction, Float.valueOf(value), true, float.class);
    }

    public static Keyframe ofFloat(float fraction) {
        return make(fraction, null, false, float.class);
    }

    public static Keyframe ofObject(float fraction, Object value) {
        return make(fraction, value, value != null, value != null ? value.getClass() : Object.class);
    }

    public static Keyframe ofObject(float fraction) {
        return make(fraction, null, false, Object.class);
    }

    public boolean hasValue() {
        return hasValue;
    }

    public Object getValue() {
        return value;
    }

    public void setValue(Object value) {
        this.value = value;
        hasValue = value != null;
    }

    public float getFraction() {
        return fraction;
    }

    public void setFraction(float fraction) {
        this.fraction = fraction;
    }

    public TimeInterpolator getInterpolator() {
        return interpolator;
    }

    public void setInterpolator(TimeInterpolator interpolator) {
        this.interpolator = interpolator;
    }

    public Class getType() {
        return type;
    }

    @Override
    public abstract Keyframe clone();
}
