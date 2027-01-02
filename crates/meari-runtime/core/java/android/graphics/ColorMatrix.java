/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/**
 * 색을 바꾸는 4줄 5칸의 행렬: 줄마다 새 빨강·초록·파랑·비침을 옛 값 넷과 더할 값으로 셈한다.
 */
public class ColorMatrix {
    private final float[] array = new float[20];

    public ColorMatrix() {
        reset();
    }

    public ColorMatrix(float[] src) {
        System.arraycopy(src, 0, array, 0, 20);
    }

    public ColorMatrix(ColorMatrix src) {
        System.arraycopy(src.array, 0, array, 0, 20);
    }

    public final float[] getArray() {
        return array;
    }

    /** 아무것도 바꾸지 않는 행렬로. */
    public void reset() {
        for (int i = 0; i < 20; i++) {
            array[i] = 0;
        }
        array[0] = array[6] = array[12] = array[18] = 1;
    }

    public void set(ColorMatrix src) {
        System.arraycopy(src.array, 0, array, 0, 20);
    }

    public void set(float[] src) {
        System.arraycopy(src, 0, array, 0, 20);
    }

    public void setScale(float rScale, float gScale, float bScale, float aScale) {
        reset();
        array[0] = rScale;
        array[6] = gScale;
        array[12] = bScale;
        array[18] = aScale;
    }

    /** 색의 축 하나(0 빨강, 1 초록, 2 파랑)를 중심으로 돌린다. */
    public void setRotate(int axis, float degrees) {
        reset();
        double radians = degrees * Math.PI / 180;
        float cos = (float) Math.cos(radians);
        float sin = (float) Math.sin(radians);
        switch (axis) {
            case 0:
                array[6] = array[12] = cos;
                array[7] = sin;
                array[11] = -sin;
                break;
            case 1:
                array[0] = array[12] = cos;
                array[2] = -sin;
                array[10] = sin;
                break;
            case 2:
                array[0] = array[6] = cos;
                array[1] = sin;
                array[5] = -sin;
                break;
            default:
                throw new RuntimeException();
        }
    }

    /** 둘을 이어 붙인다: 먼저 matB, 그다음 matA. */
    public void setConcat(ColorMatrix matA, ColorMatrix matB) {
        float[] out = new float[20];
        float[] a = matA.array;
        float[] b = matB.array;
        int index = 0;
        for (int j = 0; j < 20; j += 5) {
            for (int i = 0; i < 4; i++) {
                out[index++] = a[j] * b[i] + a[j + 1] * b[i + 5]
                        + a[j + 2] * b[i + 10] + a[j + 3] * b[i + 15];
            }
            out[index++] = a[j] * b[4] + a[j + 1] * b[9]
                    + a[j + 2] * b[14] + a[j + 3] * b[19] + a[j + 4];
        }
        System.arraycopy(out, 0, array, 0, 20);
    }

    public void preConcat(ColorMatrix prematrix) {
        setConcat(this, prematrix);
    }

    public void postConcat(ColorMatrix postmatrix) {
        setConcat(postmatrix, this);
    }

    /** 색의 짙기: 0이면 회색, 1이면 그대로. */
    public void setSaturation(float sat) {
        reset();
        float inverse = 1 - sat;
        float r = 0.213f * inverse;
        float g = 0.715f * inverse;
        float b = 0.072f * inverse;
        array[0] = r + sat;
        array[1] = g;
        array[2] = b;
        array[5] = r;
        array[6] = g + sat;
        array[7] = b;
        array[10] = r;
        array[11] = g;
        array[12] = b + sat;
    }

    public void setRGB2YUV() {
        reset();
        array[0] = 0.299f;
        array[1] = 0.587f;
        array[2] = 0.114f;
        array[5] = -0.16874f;
        array[6] = -0.33126f;
        array[7] = 0.5f;
        array[10] = 0.5f;
        array[11] = -0.41869f;
        array[12] = -0.08131f;
    }

    public void setYUV2RGB() {
        reset();
        array[2] = 1.402f;
        array[5] = 1;
        array[6] = -0.34414f;
        array[7] = -0.71414f;
        array[10] = 1;
        array[11] = 1.772f;
        array[12] = 0;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof ColorMatrix
                && java.util.Arrays.equals(array, ((ColorMatrix) other).array);
    }

    @Override
    public int hashCode() {
        return java.util.Arrays.hashCode(array);
    }
}
