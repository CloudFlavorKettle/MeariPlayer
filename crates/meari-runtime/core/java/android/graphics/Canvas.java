/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/**
 * 그리는 도구. 그려지는 곳은 Bitmap이거나 화면의 뷰다. 실제로 점을 찍는 일은 런타임이
 * 한다 (native 메서드).
 */
public class Canvas {
    /** 그릴 곳이 아직 없는 Canvas. setBitmap으로 정해야 그릴 수 있다. */
    public Canvas() {
    }

    public Canvas(Bitmap bitmap) {
        if (bitmap == null) {
            throw new NullPointerException("bitmap");
        }
        setBitmap(bitmap);
    }

    public native void setBitmap(Bitmap bitmap);

    public native int getWidth();

    public native int getHeight();

    // 좌표 옮기기와 그릴 범위

    public native int save();

    public native void restore();

    public native int getSaveCount();

    public native void restoreToCount(int saveCount);

    public native void translate(float dx, float dy);

    public native void scale(float sx, float sy);

    public final void scale(float sx, float sy, float px, float py) {
        translate(px, py);
        scale(sx, sy);
        translate(-px, -py);
    }

    public native void rotate(float degrees);

    private native void nGetMatrix(float[] six);

    private native void nSetMatrix(float a, float b, float c, float d, float e, float f);

    /** 지금 걸린 변환 (옮기기·늘이기·돌리기를 모두 합친 것). */
    public void getMatrix(Matrix out) {
        float[] m = new float[6];
        nGetMatrix(m);
        out.setValues(new float[] {m[0], m[2], m[4], m[1], m[3], m[5], 0, 0, 1});
    }

    public Matrix getMatrix() {
        Matrix out = new Matrix();
        getMatrix(out);
        return out;
    }

    /** 변환을 통째로 바꾼다. null이면 아무 변환도 없는 것으로. */
    public void setMatrix(Matrix matrix) {
        if (matrix == null) {
            nSetMatrix(1, 0, 0, 1, 0, 0);
            return;
        }
        float[] v = new float[9];
        matrix.getValues(v);
        nSetMatrix(v[Matrix.MSCALE_X], v[Matrix.MSKEW_Y], v[Matrix.MSKEW_X], v[Matrix.MSCALE_Y],
                v[Matrix.MTRANS_X], v[Matrix.MTRANS_Y]);
    }

    /** 지금 변환 안쪽에 변환 하나를 더 건다. */
    public void concat(Matrix matrix) {
        if (matrix == null) {
            return;
        }
        Matrix now = getMatrix();
        now.preConcat(matrix);
        setMatrix(now);
    }

    public final void rotate(float degrees, float px, float py) {
        translate(px, py);
        rotate(degrees);
        translate(-px, -py);
    }

    public native boolean clipRect(float left, float top, float right, float bottom);

    public boolean clipRect(int left, int top, int right, int bottom) {
        return clipRect((float) left, (float) top, (float) right, (float) bottom);
    }

    public boolean clipRect(Rect rect) {
        return clipRect((float) rect.left, (float) rect.top, (float) rect.right,
                (float) rect.bottom);
    }

    public boolean clipRect(RectF rect) {
        return clipRect(rect.left, rect.top, rect.right, rect.bottom);
    }

    // 전체 칠하기

    private native void nDrawColor(int color, String mode);

    public void drawColor(int color) {
        nDrawColor(color, "SRC_OVER");
    }

    public void drawColor(int color, PorterDuff.Mode mode) {
        nDrawColor(color, mode.name());
    }

    public void drawARGB(int a, int r, int g, int b) {
        drawColor(Color.argb(a, r, g, b));
    }

    public void drawRGB(int r, int g, int b) {
        drawColor(Color.rgb(r, g, b));
    }

    public void drawPaint(Paint paint) {
        drawColor(paint.getColor());
    }

    // 도형

    public native void drawRect(float left, float top, float right, float bottom, Paint paint);

    public void drawRect(RectF rect, Paint paint) {
        drawRect(rect.left, rect.top, rect.right, rect.bottom, paint);
    }

    public void drawRect(Rect rect, Paint paint) {
        drawRect((float) rect.left, (float) rect.top, (float) rect.right, (float) rect.bottom,
                paint);
    }

    public native void drawCircle(float cx, float cy, float radius, Paint paint);

    private native void nDrawOval(float left, float top, float right, float bottom, Paint paint);

    public void drawOval(float left, float top, float right, float bottom, Paint paint) {
        drawOval(new RectF(left, top, right, bottom), paint);
    }

    public void drawOval(RectF oval, Paint paint) {
        nDrawOval(oval.left, oval.top, oval.right, oval.bottom, paint);
    }

    private native void nDrawRoundRect(float left, float top, float right, float bottom,
            float rx, float ry, Paint paint);

    public void drawRoundRect(float left, float top, float right, float bottom, float rx,
            float ry, Paint paint) {
        drawRoundRect(new RectF(left, top, right, bottom), rx, ry, paint);
    }

    public void drawRoundRect(RectF rect, float rx, float ry, Paint paint) {
        nDrawRoundRect(rect.left, rect.top, rect.right, rect.bottom, rx, ry, paint);
    }

    public native void drawLine(float startX, float startY, float stopX, float stopY,
            Paint paint);

    /** 점 넷(x0, y0, x1, y1)마다 선 하나. */
    /** 점 하나: 붓 굵기만 한 네모(붓 끝이 둥글면 동그라미)다. */
    public void drawPoint(float x, float y, Paint paint) {
        float half = Math.max(paint.getStrokeWidth(), 1.0f) / 2;
        Paint fill = new Paint(paint);
        fill.setStyle(Paint.Style.FILL);
        if (paint.getStrokeCap() == Paint.Cap.ROUND) {
            drawCircle(x, y, half, fill);
        } else {
            drawRect(x - half, y - half, x + half, y + half, fill);
        }
    }

    public void drawPoints(float[] points, Paint paint) {
        drawPoints(points, 0, points.length, paint);
    }

    public void drawPoints(float[] points, int offset, int count, Paint paint) {
        for (int i = offset; i + 1 < offset + count; i += 2) {
            drawPoint(points[i], points[i + 1], paint);
        }
    }

    public void drawLines(float[] points, Paint paint) {
        for (int i = 0; i + 3 < points.length; i += 4) {
            drawLine(points[i], points[i + 1], points[i + 2], points[i + 3], paint);
        }
    }

    public native void drawPath(Path path, Paint paint);

    /**
     * 타원의 한 토막. `useCenter`이면 가운데까지 이어 부채꼴로, 아니면 활 모양(칠할 때는 두
     * 끝을 곧게 이은 모양)으로 그린다.
     */
    public void drawArc(RectF oval, float startAngle, float sweepAngle, boolean useCenter,
            Paint paint) {
        drawArc(oval.left, oval.top, oval.right, oval.bottom, startAngle, sweepAngle, useCenter,
                paint);
    }

    public void drawArc(float left, float top, float right, float bottom, float startAngle,
            float sweepAngle, boolean useCenter, Paint paint) {
        if (sweepAngle == 0) {
            return;
        }
        Path path = new Path();
        if (useCenter) {
            path.moveTo((left + right) / 2, (top + bottom) / 2);
            path.arcTo(left, top, right, bottom, startAngle, sweepAngle, false);
            path.close();
        } else {
            path.arcTo(left, top, right, bottom, startAngle, sweepAngle, true);
            if (Math.abs(sweepAngle) >= 360) {
                path.close();
            }
        }
        drawPath(path, paint);
    }

    // 그림

    private native void nDrawBitmap(Bitmap bitmap, int srcLeft, int srcTop, int srcRight,
            int srcBottom, float left, float top, float right, float bottom, Paint paint);

    /** 적어 둔 그리기를 다시 그린다 (메아리에서는 그려 둔 그림을 그린다). */
    public void drawPicture(Picture picture) {
        if (picture.recorded() != null) {
            drawBitmap(picture.recorded(), 0, 0, null);
        }
    }

    public void drawPicture(Picture picture, RectF dst) {
        if (picture.recorded() != null) {
            drawBitmap(picture.recorded(), null, dst, null);
        }
    }

    public void drawPicture(Picture picture, Rect dst) {
        drawPicture(picture, new RectF(dst));
    }

    public void drawBitmap(Bitmap bitmap, float left, float top, Paint paint) {
        int width = bitmap.getWidth();
        int height = bitmap.getHeight();
        nDrawBitmap(bitmap, 0, 0, width, height, left, top, left + width, top + height, paint);
    }

    public void drawBitmap(Bitmap bitmap, Rect src, RectF dst, Paint paint) {
        if (dst == null) {
            throw new NullPointerException("dst");
        }
        if (src == null) {
            nDrawBitmap(bitmap, 0, 0, bitmap.getWidth(), bitmap.getHeight(), dst.left, dst.top,
                    dst.right, dst.bottom, paint);
        } else {
            nDrawBitmap(bitmap, src.left, src.top, src.right, src.bottom, dst.left, dst.top,
                    dst.right, dst.bottom, paint);
        }
    }

    public void drawBitmap(Bitmap bitmap, Rect src, Rect dst, Paint paint) {
        if (dst == null) {
            throw new NullPointerException("dst");
        }
        drawBitmap(bitmap, src, new RectF(dst), paint);
    }

    // 글자

    /** (x, y)는 글자의 밑줄 자리다. */
    public native void drawText(String text, float x, float y, Paint paint);

    public void drawText(String text, int start, int end, float x, float y, Paint paint) {
        drawText(text.substring(start, end), x, y, paint);
    }

    public void drawText(CharSequence text, int start, int end, float x, float y, Paint paint) {
        drawText(text.subSequence(start, end).toString(), x, y, paint);
    }

    /**
     * 지금 그릴 수 있는 범위. 메아리는 잘라 둔 범위(clipRect)를 돌려주지 못해, 언제나 그림
     * 전체라고 답한다.
     */
    public boolean getClipBounds(Rect bounds) {
        bounds.set(0, 0, getWidth(), getHeight());
        return getWidth() > 0 && getHeight() > 0;
    }

    public final Rect getClipBounds() {
        Rect bounds = new Rect();
        getClipBounds(bounds);
        return bounds;
    }
}
