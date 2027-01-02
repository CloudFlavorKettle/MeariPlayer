/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable;

import android.graphics.Canvas;
import android.graphics.Rect;

/**
 * 다른 그릴 것을 돌려서 그리는 것. 폰에서는 단계(level)에 따라 처음 각도에서 끝 각도로 돌지만,
 * 메아리는 단계를 쓰지 않아 언제나 처음 각도다. 도는 가운데는 자리의 한가운데다.
 */
public class RotateDrawable extends DrawableWrapper {
    private Drawable inner;
    private float fromDegrees;
    private float toDegrees;

    public RotateDrawable() {
        super(null);
    }

    /** 런타임이 XML의 rotate 요소로 만든다. */
    public RotateDrawable(Drawable drawable, float fromDegrees, float toDegrees) {
        super(drawable);
        inner = drawable;
        this.fromDegrees = fromDegrees;
        this.toDegrees = toDegrees;
    }

    public Drawable getDrawable() {
        return inner;
    }

    @Override
    public void setDrawable(Drawable drawable) {
        super.setDrawable(drawable);
        inner = drawable;
    }

    public void setFromDegrees(float degrees) {
        fromDegrees = degrees;
    }

    public float getFromDegrees() {
        return fromDegrees;
    }

    public void setToDegrees(float degrees) {
        toDegrees = degrees;
    }

    public float getToDegrees() {
        return toDegrees;
    }

    public void draw(Canvas canvas) {
        if (inner == null) {
            return;
        }
        Rect bounds = getBounds();
        inner.setBounds(bounds);
        int saved = canvas.save();
        canvas.rotate(fromDegrees, bounds.exactCenterX(), bounds.exactCenterY());
        inner.draw(canvas);
        canvas.restoreToCount(saved);
    }

    public int getIntrinsicWidth() {
        return inner == null ? -1 : inner.getIntrinsicWidth();
    }

    public int getIntrinsicHeight() {
        return inner == null ? -1 : inner.getIntrinsicHeight();
    }

    public void setAlpha(int alpha) {
        if (inner != null) {
            inner.setAlpha(alpha);
        }
    }
}
