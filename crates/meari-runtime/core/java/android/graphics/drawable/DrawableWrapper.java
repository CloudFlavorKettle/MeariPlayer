/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable;

import android.graphics.Canvas;
import android.graphics.ColorFilter;
import android.graphics.Rect;

/** 다른 그릴 것 하나를 감싼 것. 모든 일을 안의 것에 넘긴다. */
public abstract class DrawableWrapper extends Drawable implements Drawable.Callback {
    private Drawable inner;

    public DrawableWrapper(Drawable dr) {
        setDrawable(dr);
    }

    public void setDrawable(Drawable dr) {
        if (inner != null) {
            inner.setCallback(null);
        }
        inner = dr;
        if (dr != null) {
            dr.setCallback(this);
            dr.setBounds(getBounds());
        }
        invalidateSelf();
    }

    public Drawable getDrawable() {
        return inner;
    }

    @Override
    public void draw(Canvas canvas) {
        if (inner != null) {
            inner.draw(canvas);
        }
    }

    @Override
    protected void onBoundsChange(Rect bounds) {
        if (inner != null) {
            inner.setBounds(bounds);
        }
    }

    @Override
    public int getIntrinsicWidth() {
        return inner != null ? inner.getIntrinsicWidth() : -1;
    }

    @Override
    public int getIntrinsicHeight() {
        return inner != null ? inner.getIntrinsicHeight() : -1;
    }

    @Override
    public boolean getPadding(Rect padding) {
        return inner != null && inner.getPadding(padding);
    }

    @Override
    public void setAlpha(int alpha) {
        if (inner != null) {
            inner.setAlpha(alpha);
        }
    }

    @Override
    public void setColorFilter(ColorFilter colorFilter) {
        if (inner != null) {
            inner.setColorFilter(colorFilter);
        }
    }

    @Override
    public int getOpacity() {
        return inner != null ? inner.getOpacity() : android.graphics.PixelFormat.TRANSPARENT;
    }

    @Override
    public boolean isStateful() {
        return inner != null && inner.isStateful();
    }

    @Override
    protected boolean onStateChange(int[] state) {
        if (inner != null && inner.isStateful()) {
            return inner.setState(state);
        }
        return false;
    }

    @Override
    protected boolean onLevelChange(int level) {
        return inner != null && inner.setLevel(level);
    }

    @Override
    public boolean setVisible(boolean visible, boolean restart) {
        boolean changed = super.setVisible(visible, restart);
        return (inner != null && inner.setVisible(visible, restart)) || changed;
    }

    public void invalidateDrawable(Drawable who) {
        invalidateSelf();
    }

    public void scheduleDrawable(Drawable who, Runnable what, long when) {
        scheduleSelf(what, when);
    }

    public void unscheduleDrawable(Drawable who, Runnable what) {
        unscheduleSelf(what);
    }
}
