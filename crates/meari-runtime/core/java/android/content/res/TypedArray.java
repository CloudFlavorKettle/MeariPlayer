/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.res;

import android.graphics.drawable.Drawable;
import dev.meari.android.Host;

/**
 * 값 여럿을 자리 번호로 꺼내는 묶음: 배열 리소스(obtainTypedArray)나, 화면 XML의 속성
 * 가운데 앱이 고른 것들(obtainStyledAttributes).
 * 값은 글자(String), 정수·색·참거짓(Integer), 실수·크기(Float. 크기는 픽셀) 가운데 하나이고,
 * 리소스를 가리키는 값이면 그 번호도 함께 갖는다.
 */
public class TypedArray {
    private final Object[] values;
    private final int[] references;
    private final android.content.Context context;

    public TypedArray(android.content.Context context, Object[] values, int[] references) {
        // Context 없이 만든 테마에서 온 묶음도 리소스를 찾을 수 있어야 한다.
        this.context = context != null ? context : Host.anyContext();
        this.values = values;
        this.references = references;
    }

    public int length() {
        return values.length;
    }

    public int getIndexCount() {
        int count = 0;
        for (int i = 0; i < values.length; i++) {
            if (hasValue(i)) {
                count++;
            }
        }
        return count;
    }

    public int getIndex(int at) {
        for (int i = 0; i < values.length; i++) {
            if (hasValue(i) && at-- == 0) {
                return i;
            }
        }
        return -1;
    }

    public boolean hasValue(int index) {
        return index >= 0 && index < values.length
                && (values[index] != null || references[index] != 0);
    }

    private Object value(int index) {
        return index >= 0 && index < values.length ? values[index] : null;
    }

    /**
     * 값을 종류와 함께 꺼낸다. 메아리는 값의 종류를 다 기억하지 않아 어림한다: 위쪽 바이트가
     * 찬 정수는 색, 그 밖의 정수는 그냥 정수, 실수는 실수(크기도 점 수로 바뀐 실수다).
     */
    public boolean getValue(int index, android.util.TypedValue outValue) {
        Object value = value(index);
        if (value == null) {
            return false;
        }
        outValue.resourceId = references[index];
        outValue.string = null;
        if (value instanceof Integer) {
            int number = (Integer) value;
            outValue.type = (number >>> 24) != 0 ? android.util.TypedValue.TYPE_INT_COLOR_ARGB8
                    : android.util.TypedValue.TYPE_INT_DEC;
            outValue.data = number;
        } else if (value instanceof Boolean) {
            outValue.type = android.util.TypedValue.TYPE_INT_BOOLEAN;
            outValue.data = ((Boolean) value) ? -1 : 0;
        } else if (value instanceof Float) {
            outValue.type = android.util.TypedValue.TYPE_FLOAT;
            outValue.data = Float.floatToIntBits((Float) value);
        } else {
            outValue.type = android.util.TypedValue.TYPE_STRING;
            outValue.string = value.toString();
            outValue.data = value.toString().hashCode();
            outValue.assetCookie = 1;
        }
        return true;
    }

    public android.util.TypedValue peekValue(int index) {
        android.util.TypedValue value = new android.util.TypedValue();
        return getValue(index, value) ? value : null;
    }

    public int getType(int index) {
        android.util.TypedValue value = peekValue(index);
        return value == null ? android.util.TypedValue.TYPE_NULL : value.type;
    }

    public String getString(int index) {
        Object value = value(index);
        return value == null ? null : value.toString();
    }

    public CharSequence getText(int index) {
        return getString(index);
    }

    public int getInt(int index, int defValue) {
        Object value = value(index);
        if (value instanceof Integer) {
            return (Integer) value;
        }
        if (value instanceof Float) {
            return (int) (float) (Float) value;
        }
        return defValue;
    }

    public int getInteger(int index, int defValue) {
        return getInt(index, defValue);
    }

    public int getColor(int index, int defValue) {
        return getInt(index, defValue);
    }

    public boolean getBoolean(int index, boolean defValue) {
        Object value = value(index);
        if (value instanceof Integer) {
            return (Integer) value != 0;
        }
        if (value instanceof String) {
            return "true".equals(value);
        }
        return defValue;
    }

    public float getFloat(int index, float defValue) {
        Object value = value(index);
        if (value instanceof Float) {
            return (Float) value;
        }
        if (value instanceof Integer) {
            return (Integer) value;
        }
        return defValue;
    }

    /** 몫으로 적힌 값 (`50%`는 base의 절반, `50%p`는 pbase의 절반). */
    public float getFraction(int index, int base, int pbase, float defValue) {
        Object value = value(index);
        if (value instanceof Float) {
            return ((Float) value) * base;
        }
        if (value instanceof Integer) {
            return ((Integer) value) * (float) base;
        }
        return defValue;
    }

    public float getDimension(int index, float defValue) {
        return getFloat(index, defValue);
    }

    public int getDimensionPixelSize(int index, int defValue) {
        Object value = value(index);
        return value == null ? defValue : Math.round(getFloat(index, defValue));
    }

    public int getDimensionPixelOffset(int index, int defValue) {
        Object value = value(index);
        return value == null ? defValue : (int) getFloat(index, defValue);
    }

    public int getLayoutDimension(int index, int defValue) {
        return getDimensionPixelSize(index, defValue);
    }

    /** 없으면 그 이름을 담은 오류다 (layout_width·height처럼 꼭 있어야 하는 값에 쓴다). */
    public int getLayoutDimension(int index, String name) {
        if (!hasValue(index)) {
            throw new UnsupportedOperationException("Binary XML file"
                    + ": You must supply a " + name + " attribute.");
        }
        return getDimensionPixelSize(index, 0);
    }

    public int getResourceId(int index, int defValue) {
        if (index >= 0 && index < references.length && references[index] != 0) {
            return references[index];
        }
        return defValue;
    }

    public Drawable getDrawable(int index) {
        int id = getResourceId(index, 0);
        if (id != 0) {
            return Host.drawable(context, id);
        }
        Object value = value(index);
        return value instanceof Integer ? Host.colorDrawable((Integer) value) : null;
    }

    public ColorStateList getColorStateList(int index) {
        Object value = value(index);
        return value instanceof Integer ? ColorStateList.valueOf((Integer) value) : null;
    }

    public CharSequence[] getTextArray(int index) {
        int id = getResourceId(index, 0);
        return id == 0 ? null : context.getResources().getStringArray(id);
    }

    public Resources getResources() {
        return context.getResources();
    }

    public void recycle() {
    }

    /** 설정(화면 방향 등)이 바뀌면 달라지는 값이 있는가: 메아리의 리소스는 달라지지 않는다. */
    public int getChangingConfigurations() {
        return 0;
    }
}
