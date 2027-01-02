/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable;

import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Rect;
import android.graphics.drawable.shapes.RectShape;
import android.graphics.drawable.shapes.Shape;

/** 도형 하나를 Paint로 그리는 것. */
public class ShapeDrawable extends Drawable {
    private Shape shape;
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private int intrinsicWidth = -1;
    private int intrinsicHeight = -1;
    private Rect padding;

    public ShapeDrawable() {
        this(new RectShape());
    }

    public ShapeDrawable(Shape shape) {
        this.shape = shape;
    }

    public Shape getShape() {
        return shape;
    }

    public void setShape(Shape shape) {
        this.shape = shape;
        invalidateSelf();
    }

    public Paint getPaint() {
        return paint;
    }

    public void setPadding(int left, int top, int right, int bottom) {
        padding = new Rect(left, top, right, bottom);
    }

    public void setPadding(Rect padding) {
        this.padding = padding == null ? null : new Rect(padding);
    }

    @Override
    public boolean getPadding(Rect out) {
        if (padding == null) {
            return super.getPadding(out);
        }
        out.set(padding);
        return true;
    }

    public void setIntrinsicWidth(int width) {
        intrinsicWidth = width;
    }

    public void setIntrinsicHeight(int height) {
        intrinsicHeight = height;
    }

    @Override
    public int getIntrinsicWidth() {
        return intrinsicWidth;
    }

    @Override
    public int getIntrinsicHeight() {
        return intrinsicHeight;
    }

    @Override
    public void setAlpha(int alpha) {
        paint.setAlpha(alpha);
    }

    @Override
    public int getAlpha() {
        return paint.getAlpha();
    }

    protected void onDraw(Shape shape, Canvas canvas, Paint paint) {
        shape.draw(canvas, paint);
    }

    @Override
    public void draw(Canvas canvas) {
        if (shape == null) {
            return;
        }
        Rect bounds = getBounds();
        shape.resize(bounds.width(), bounds.height());
        canvas.save();
        canvas.translate(bounds.left, bounds.top);
        onDraw(shape, canvas, paint);
        canvas.restore();
    }
}
