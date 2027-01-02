/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.util;

/** 리소스 값 하나를 담는 그릇과, 크기 단위를 픽셀로 바꾸는 계산. */
public class TypedValue {
    public static final int TYPE_NULL = 0;
    public static final int TYPE_REFERENCE = 1;
    public static final int TYPE_STRING = 3;
    public static final int TYPE_FLOAT = 4;
    public static final int TYPE_DIMENSION = 5;
    public static final int TYPE_INT_DEC = 0x10;
    public static final int TYPE_INT_BOOLEAN = 0x12;
    public static final int TYPE_FIRST_COLOR_INT = 0x1c;
    public static final int TYPE_LAST_COLOR_INT = 0x1f;
    public static final int COMPLEX_UNIT_PX = 0;
    public static final int COMPLEX_UNIT_DIP = 1;
    public static final int COMPLEX_UNIT_SP = 2;
    public static final int COMPLEX_UNIT_PT = 3;
    public static final int COMPLEX_UNIT_IN = 4;
    public static final int COMPLEX_UNIT_MM = 5;

    public int type;
    public CharSequence string;
    public int data;
    public int resourceId;
    public int density;
    /** 폰에서는 값이 든 꾸러미의 번호. 메아리에는 앱 하나뿐이라 언제나 0이다. */
    public int assetCookie;
    public int changingConfigurations;

    /** 단위가 붙은 크기를 픽셀로. */
    public static float applyDimension(int unit, float value, DisplayMetrics metrics) {
        switch (unit) {
            case COMPLEX_UNIT_PX:
                return value;
            case COMPLEX_UNIT_DIP:
                return value * metrics.density;
            case COMPLEX_UNIT_SP:
                return value * metrics.scaledDensity;
            case COMPLEX_UNIT_PT:
                return value * metrics.xdpi * (1.0f / 72);
            case COMPLEX_UNIT_IN:
                return value * metrics.xdpi;
            case COMPLEX_UNIT_MM:
                return value * metrics.xdpi * (1.0f / 25.4f);
            default:
                return 0;
        }
    }

    public static final int TYPE_ATTRIBUTE = 2;
    public static final int TYPE_INT_HEX = 0x11;
    public static final int TYPE_FIRST_INT = 0x10;
    public static final int TYPE_LAST_INT = 0x1f;
    public static final int TYPE_INT_COLOR_ARGB8 = 0x1c;
    public static final int COMPLEX_UNIT_SHIFT = 0;
    public static final int COMPLEX_UNIT_MASK = 0xf;

    /** 런타임이 값을 적는다. */
    void fill(int type, int data, CharSequence string, int resourceId) {
        this.type = type;
        // 폰에서 글 값의 data는 글 목록에서의 번호다: 글마다 다르다 (그 번호로 캐시를 찾는
        // 라이브러리가 있다). 메아리는 글의 해시를 준다.
        this.data = type == TYPE_STRING && string != null ? string.toString().hashCode() : data;
        this.string = string;
        this.resourceId = resourceId;
        this.assetCookie = 1;
    }

    public void setTo(TypedValue other) {
        type = other.type;
        data = other.data;
        string = other.string;
        resourceId = other.resourceId;
        density = other.density;
    }

    /** 크기 값의 숫자 부분. 메아리가 적는 크기 값은 소수점 아래 8비트다. */
    public static float complexToFloat(int complex) {
        return (complex >> 8) / 256f;
    }

    public static float complexToDimension(int data, DisplayMetrics metrics) {
        return applyDimension(data & COMPLEX_UNIT_MASK, complexToFloat(data), metrics);
    }

    public static int complexToDimensionPixelOffset(int data, DisplayMetrics metrics) {
        return (int) complexToDimension(data, metrics);
    }

    public static int complexToDimensionPixelSize(int data, DisplayMetrics metrics) {
        float value = complexToFloat(data);
        float size = complexToDimension(data, metrics);
        int rounded = (int) (size >= 0 ? size + 0.5f : size - 0.5f);
        if (rounded != 0) {
            return rounded;
        }
        return value == 0 ? 0 : (value > 0 ? 1 : -1);
    }

    public float getDimension(DisplayMetrics metrics) {
        return complexToDimension(data, metrics);
    }

    public int getComplexUnit() {
        return data & COMPLEX_UNIT_MASK;
    }

    public CharSequence coerceToString() {
        if (type == TYPE_STRING) {
            return string;
        }
        if (type == TYPE_NULL) {
            return null;
        }
        if (type == TYPE_FLOAT) {
            return Float.toString(getFloat());
        }
        if (type == TYPE_INT_BOOLEAN) {
            return data != 0 ? "true" : "false";
        }
        if (type >= TYPE_FIRST_COLOR_INT && type <= TYPE_LAST_COLOR_INT) {
            return "#" + Integer.toHexString(data);
        }
        return Integer.toString(data);
    }

    public float getFloat() {
        return Float.intBitsToFloat(data);
    }
}
