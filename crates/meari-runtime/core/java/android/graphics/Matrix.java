/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/**
 * 점을 옮기고 늘이고 돌리는 3x3 행렬. 메아리의 것은 아래 줄이 (0, 0, 1)인 것만 제대로
 * 다룬다 (원근은 없다). Path.transform과 점·네모 옮기기에 쓴다. Canvas에 행렬을 통째로
 * 거는 것(concat, setMatrix)과 Bitmap을 행렬로 그리는 것은 없다.
 */
public class Matrix {
    public static final int MSCALE_X = 0;
    public static final int MSKEW_X = 1;
    public static final int MTRANS_X = 2;
    public static final int MSKEW_Y = 3;
    public static final int MSCALE_Y = 4;
    public static final int MTRANS_Y = 5;
    public static final int MPERSP_0 = 6;
    public static final int MPERSP_1 = 7;
    public static final int MPERSP_2 = 8;

    /** 늘이는 네모를 어떻게 맞출지. */
    public enum ScaleToFit {
        FILL, START, CENTER, END
    }

    // [a c e; b d f]: x' = a*x + c*y + e, y' = b*x + d*y + f
    private float a = 1;
    private float b;
    private float c;
    private float d = 1;
    private float e;
    private float f;

    public Matrix() {
    }

    public Matrix(Matrix src) {
        set(src);
    }

    public void set(Matrix src) {
        if (src == null) {
            reset();
            return;
        }
        a = src.a;
        b = src.b;
        c = src.c;
        d = src.d;
        e = src.e;
        f = src.f;
    }

    public void reset() {
        put(1, 0, 0, 1, 0, 0);
    }

    private void put(float a, float b, float c, float d, float e, float f) {
        this.a = a;
        this.b = b;
        this.c = c;
        this.d = d;
        this.e = e;
        this.f = f;
    }

    public boolean isIdentity() {
        return a == 1 && b == 0 && c == 0 && d == 1 && e == 0 && f == 0;
    }

    public boolean isAffine() {
        return true;
    }

    public void setTranslate(float dx, float dy) {
        put(1, 0, 0, 1, dx, dy);
    }

    public void setScale(float sx, float sy) {
        put(sx, 0, 0, sy, 0, 0);
    }

    public void setScale(float sx, float sy, float px, float py) {
        put(sx, 0, 0, sy, px - sx * px, py - sy * py);
    }

    public void setRotate(float degrees) {
        double radians = Math.toRadians(degrees);
        float sin = (float) Math.sin(radians);
        float cos = (float) Math.cos(radians);
        put(cos, sin, -sin, cos, 0, 0);
    }

    public void setRotate(float degrees, float px, float py) {
        setRotate(degrees);
        e = px - a * px - c * py;
        f = py - b * px - d * py;
    }

    public void setSkew(float kx, float ky) {
        put(1, ky, kx, 1, 0, 0);
    }

    /** this = first 다음에 second를 하는 행렬 (second × first). */
    private void compose(Matrix first, Matrix second) {
        put(second.a * first.a + second.c * first.b,
                second.b * first.a + second.d * first.b,
                second.a * first.c + second.c * first.d,
                second.b * first.c + second.d * first.d,
                second.a * first.e + second.c * first.f + second.e,
                second.b * first.e + second.d * first.f + second.f);
    }

    public boolean setConcat(Matrix left, Matrix right) {
        compose(new Matrix(right), new Matrix(left));
        return true;
    }

    public boolean preConcat(Matrix other) {
        compose(new Matrix(other), new Matrix(this));
        return true;
    }

    public boolean postConcat(Matrix other) {
        compose(new Matrix(this), new Matrix(other));
        return true;
    }

    private static Matrix translation(float dx, float dy) {
        Matrix m = new Matrix();
        m.setTranslate(dx, dy);
        return m;
    }

    private static Matrix scaling(float sx, float sy, float px, float py) {
        Matrix m = new Matrix();
        m.setScale(sx, sy, px, py);
        return m;
    }

    private static Matrix rotation(float degrees, float px, float py) {
        Matrix m = new Matrix();
        m.setRotate(degrees, px, py);
        return m;
    }

    public boolean preTranslate(float dx, float dy) {
        return preConcat(translation(dx, dy));
    }

    public boolean postTranslate(float dx, float dy) {
        return postConcat(translation(dx, dy));
    }

    public boolean preScale(float sx, float sy) {
        return preConcat(scaling(sx, sy, 0, 0));
    }

    public boolean preScale(float sx, float sy, float px, float py) {
        return preConcat(scaling(sx, sy, px, py));
    }

    public boolean postScale(float sx, float sy) {
        return postConcat(scaling(sx, sy, 0, 0));
    }

    public boolean postScale(float sx, float sy, float px, float py) {
        return postConcat(scaling(sx, sy, px, py));
    }

    public boolean preRotate(float degrees) {
        return preConcat(rotation(degrees, 0, 0));
    }

    public boolean preRotate(float degrees, float px, float py) {
        return preConcat(rotation(degrees, px, py));
    }

    public boolean postRotate(float degrees) {
        return postConcat(rotation(degrees, 0, 0));
    }

    public boolean postRotate(float degrees, float px, float py) {
        return postConcat(rotation(degrees, px, py));
    }

    /** 거꾸로 하는 행렬을 `inverse`에 담는다. 거꾸로 할 수 없으면 false. */
    public boolean invert(Matrix inverse) {
        float det = a * d - b * c;
        if (det == 0 || Float.isNaN(det)) {
            return false;
        }
        float na = d / det;
        float nb = -b / det;
        float nc = -c / det;
        float nd = a / det;
        float ne = -(na * e + nc * f);
        float nf = -(nb * e + nd * f);
        if (inverse != null) {
            inverse.put(na, nb, nc, nd, ne, nf);
        }
        return true;
    }

    public void mapPoints(float[] points) {
        mapPoints(points, 0, points, 0, points.length / 2);
    }

    public void mapPoints(float[] dst, float[] src) {
        mapPoints(dst, 0, src, 0, src.length / 2);
    }

    public void mapPoints(float[] dst, int dstIndex, float[] src, int srcIndex, int pointCount) {
        for (int i = 0; i < pointCount; i++) {
            float x = src[srcIndex + 2 * i];
            float y = src[srcIndex + 2 * i + 1];
            dst[dstIndex + 2 * i] = a * x + c * y + e;
            dst[dstIndex + 2 * i + 1] = b * x + d * y + f;
        }
    }

    /** 자리 옮김을 뺀 나머지(늘이기·돌리기)만 한다. */
    public void mapVectors(float[] vectors) {
        for (int i = 0; i + 1 < vectors.length; i += 2) {
            float x = vectors[i];
            float y = vectors[i + 1];
            vectors[i] = a * x + c * y;
            vectors[i + 1] = b * x + d * y;
        }
    }

    public float mapRadius(float radius) {
        double sx = Math.sqrt(a * a + b * b);
        double sy = Math.sqrt(c * c + d * d);
        return (float) (radius * Math.sqrt(sx * sy));
    }

    /** 네모의 네 귀를 옮기고 그것을 에워싸는 네모로 바꾼다. */
    public boolean mapRect(RectF rect) {
        return mapRect(rect, rect);
    }

    public boolean mapRect(RectF dst, RectF src) {
        float[] corners = {src.left, src.top, src.right, src.top, src.right, src.bottom,
                src.left, src.bottom};
        mapPoints(corners);
        float left = corners[0];
        float right = corners[0];
        float top = corners[1];
        float bottom = corners[1];
        for (int i = 2; i < 8; i += 2) {
            left = Math.min(left, corners[i]);
            right = Math.max(right, corners[i]);
            top = Math.min(top, corners[i + 1]);
            bottom = Math.max(bottom, corners[i + 1]);
        }
        dst.set(left, top, right, bottom);
        return b == 0 && c == 0;
    }

    /** `src` 네모를 `dst` 네모에 맞추는 행렬로 만든다. */
    public boolean setRectToRect(RectF src, RectF dst, ScaleToFit stf) {
        if (src.width() <= 0 || src.height() <= 0) {
            reset();
            return false;
        }
        float sx = dst.width() / src.width();
        float sy = dst.height() / src.height();
        float dx = 0;
        float dy = 0;
        if (stf != ScaleToFit.FILL) {
            float scale = Math.min(sx, sy);
            float spareX = dst.width() - src.width() * scale;
            float spareY = dst.height() - src.height() * scale;
            if (stf == ScaleToFit.CENTER) {
                dx = spareX / 2;
                dy = spareY / 2;
            } else if (stf == ScaleToFit.END) {
                dx = spareX;
                dy = spareY;
            }
            sx = scale;
            sy = scale;
        }
        put(sx, 0, 0, sy, dst.left - src.left * sx + dx, dst.top - src.top * sy + dy);
        return true;
    }

    public void getValues(float[] values) {
        values[MSCALE_X] = a;
        values[MSKEW_X] = c;
        values[MTRANS_X] = e;
        values[MSKEW_Y] = b;
        values[MSCALE_Y] = d;
        values[MTRANS_Y] = f;
        values[MPERSP_0] = 0;
        values[MPERSP_1] = 0;
        values[MPERSP_2] = 1;
    }

    public void setValues(float[] values) {
        put(values[MSCALE_X], values[MSKEW_Y], values[MSKEW_X], values[MSCALE_Y],
                values[MTRANS_X], values[MTRANS_Y]);
    }

    @Override
    public boolean equals(Object other) {
        if (!(other instanceof Matrix)) {
            return false;
        }
        Matrix m = (Matrix) other;
        return a == m.a && b == m.b && c == m.c && d == m.d && e == m.e && f == m.f;
    }

    @Override
    public int hashCode() {
        return 44;
    }

    @Override
    public String toString() {
        return "Matrix{[" + a + ", " + c + ", " + e + "][" + b + ", " + d + ", " + f
                + "][0.0, 0.0, 1.0]}";
    }
}
