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
        this.context = context;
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
}
