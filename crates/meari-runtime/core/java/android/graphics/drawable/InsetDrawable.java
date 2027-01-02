/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable;

import android.graphics.Canvas;
import android.graphics.Rect;

/** 다른 그릴 것을 가장자리에서 조금 들여 그리는 것. */
public class InsetDrawable extends DrawableWrapper {
    private final Drawable inner;
    private final int left;
    private final int top;
    private final int right;
    private final int bottom;

    public InsetDrawable(Drawable drawable, int inset) {
        this(drawable, inset, inset, inset, inset);
    }

    public InsetDrawable(Drawable drawable, int insetLeft, int insetTop, int insetRight,
            int insetBottom) {
        super(drawable);
        inner = drawable;
        left = insetLeft;
        top = insetTop;
        right = insetRight;
        bottom = insetBottom;
    }

    public Drawable getDrawable() {
        return inner;
    }

    public void draw(Canvas canvas) {
        if (inner == null) {
            return;
        }
        Rect bounds = getBounds();
        inner.setBounds(bounds.left + left, bounds.top + top, bounds.right - right,
                bounds.bottom - bottom);
        inner.draw(canvas);
    }

    public int getIntrinsicWidth() {
        int width = inner == null ? -1 : inner.getIntrinsicWidth();
        return width < 0 ? -1 : width + left + right;
    }

    public int getIntrinsicHeight() {
        int height = inner == null ? -1 : inner.getIntrinsicHeight();
        return height < 0 ? -1 : height + top + bottom;
    }

    public boolean getPadding(Rect padding) {
        padding.set(left, top, right, bottom);
        return (left | top | right | bottom) != 0;
    }

    public void setAlpha(int alpha) {
        if (inner != null) {
            inner.setAlpha(alpha);
        }
    }
}
