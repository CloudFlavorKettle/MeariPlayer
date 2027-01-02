/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable;

import android.graphics.Canvas;
import android.graphics.Rect;

/** 단계(level, 0~10000)에 따라 다른 그릴 것의 크기를 줄여 그리는 것. 단계가 0이면 그리지 않는다. */
public class ScaleDrawable extends DrawableWrapper {
    private final Drawable inner;
    private final int gravity;
    private final float scaleWidth;
    private final float scaleHeight;

    public ScaleDrawable(Drawable drawable, int gravity, float scaleWidth, float scaleHeight) {
        super(drawable);
        inner = drawable;
        this.gravity = gravity;
        this.scaleWidth = scaleWidth;
        this.scaleHeight = scaleHeight;
    }

    public Drawable getDrawable() {
        return inner;
    }

    public void draw(Canvas canvas) {
        int level = getLevel();
        if (inner == null || level == 0) {
            return;
        }
        Rect bounds = getBounds();
        int width = bounds.width();
        int height = bounds.height();
        if (scaleWidth > 0) {
            width -= (int) (width * scaleWidth * (10000 - level) / 10000f);
        }
        if (scaleHeight > 0) {
            height -= (int) (height * scaleHeight * (10000 - level) / 10000f);
        }
        if (width <= 0 || height <= 0) {
            return;
        }
        // 놓을 자리: 가로는 왼쪽(3)·오른쪽(5)·가운데, 세로는 위(48)·아래(80)·가운데.
        int left = bounds.left + (bounds.width() - width) / 2;
        if ((gravity & 7) == 3) {
            left = bounds.left;
        } else if ((gravity & 7) == 5) {
            left = bounds.right - width;
        }
        int top = bounds.top + (bounds.height() - height) / 2;
        if ((gravity & 112) == 48) {
            top = bounds.top;
        } else if ((gravity & 112) == 80) {
            top = bounds.bottom - height;
        }
        inner.setBounds(left, top, left + width, top + height);
        inner.draw(canvas);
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
