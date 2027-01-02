/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable;

import android.graphics.Canvas;
import android.graphics.ColorFilter;
import android.graphics.PorterDuff;
import android.graphics.Rect;

/** 그릴 수 있는 것: 뷰의 바탕, 그림 뷰의 그림. 자리(bounds)를 받아 그 안에 그린다. */
public abstract class Drawable {
    public interface Callback {
        void invalidateDrawable(Drawable who);

        void scheduleDrawable(Drawable who, Runnable what, long when);

        void unscheduleDrawable(Drawable who, Runnable what);
    }

    private final Rect bounds = new Rect();
    private int[] state = new int[0];
    private int level;
    private boolean visible = true;
    private Callback callback;

    public abstract void draw(Canvas canvas);

    public void setBounds(int left, int top, int right, int bottom) {
        boolean changed = bounds.left != left || bounds.top != top
                || bounds.right != right || bounds.bottom != bottom;
        bounds.set(left, top, right, bottom);
        if (changed) {
            onBoundsChange(bounds);
        }
    }

    public void setBounds(Rect rect) {
        setBounds(rect.left, rect.top, rect.right, rect.bottom);
    }

    public final Rect getBounds() {
        return bounds;
    }

    public final Rect copyBounds() {
        return new Rect(bounds);
    }

    public final void copyBounds(Rect into) {
        into.set(bounds);
    }

    protected void onBoundsChange(Rect bounds) {
    }

    /** 제 크기. 정해진 크기가 없으면 -1. */
    public int getIntrinsicWidth() {
        return -1;
    }

    public int getIntrinsicHeight() {
        return -1;
    }

    public int getMinimumWidth() {
        int width = getIntrinsicWidth();
        return width > 0 ? width : 0;
    }

    public int getMinimumHeight() {
        int height = getIntrinsicHeight();
        return height > 0 ? height : 0;
    }

    public void setAlpha(int alpha) {
    }

    public int getAlpha() {
        return 255;
    }

    /** 그림에 색 입히기는 아직 없다. */
    public void setTint(int tintColor) {
        dev.meari.android.Host.notice("Drawable.setTint");
    }

    public void setTintList(android.content.res.ColorStateList tint) {
        dev.meari.android.Host.notice("Drawable.setTintList");
    }

    public void setTintMode(PorterDuff.Mode tintMode) {
    }

    public void setColorFilter(ColorFilter filter) {
    }

    public void setColorFilter(int color, PorterDuff.Mode mode) {
    }

    public void clearColorFilter() {
    }

    public void setDither(boolean dither) {
    }

    public void setFilterBitmap(boolean filter) {
    }

    /** -3: 비치는 곳이 있다 (PixelFormat.TRANSLUCENT). */
    public int getOpacity() {
        return -3;
    }

    public boolean isStateful() {
        return false;
    }

    public boolean setState(int[] stateSet) {
        state = stateSet;
        return onStateChange(stateSet);
    }

    public int[] getState() {
        return state;
    }

    protected boolean onStateChange(int[] state) {
        return false;
    }

    public final boolean setLevel(int level) {
        this.level = level;
        return onLevelChange(level);
    }

    public final int getLevel() {
        return level;
    }

    protected boolean onLevelChange(int level) {
        return false;
    }

    public boolean setVisible(boolean visible, boolean restart) {
        boolean changed = this.visible != visible;
        this.visible = visible;
        return changed;
    }

    public final boolean isVisible() {
        return visible;
    }

    public final void setCallback(Callback callback) {
        this.callback = callback;
    }

    public Callback getCallback() {
        return callback;
    }

    public void invalidateSelf() {
        if (callback != null) {
            callback.invalidateDrawable(this);
        }
    }

    public Drawable mutate() {
        return this;
    }

    public Drawable getCurrent() {
        return this;
    }

    public boolean getPadding(Rect padding) {
        padding.set(0, 0, 0, 0);
        return false;
    }
}
