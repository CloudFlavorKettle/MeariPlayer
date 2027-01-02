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
public abstract class Drawable implements Cloneable {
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

    /**
     * 그릴 것을 다시 찍어 낼 틀. 앱이 가져온 그릴 것(AppCompat의 것 등)이 물려받아 쓴다.
     */
    public abstract static class ConstantState {
        public abstract Drawable newDrawable();

        public Drawable newDrawable(android.content.res.Resources res) {
            return newDrawable();
        }

        public Drawable newDrawable(android.content.res.Resources res,
                android.content.res.Resources.Theme theme) {
            return newDrawable(res);
        }

        public abstract int getChangingConfigurations();

        public boolean canApplyTheme() {
            return false;
        }
    }

    /**
     * 메아리의 그릴 것들의 틀: 찍어 낼 때마다 그 그릴 것을 얕게 베낀다 (속의 그림·색 목록 등은
     * 함께 쓴다. 폰에서 mutate()를 부르기 전의 그릴 것들이 그렇듯이).
     */
    private static final class Copies extends ConstantState {
        private final Drawable original;

        Copies(Drawable original) {
            this.original = original;
        }

        @Override
        public Drawable newDrawable() {
            return original.copy();
        }

        @Override
        public int getChangingConfigurations() {
            return 0;
        }
    }

    private ConstantState copies;

    Drawable copy() {
        try {
            Drawable made = (Drawable) super.clone();
            made.callback = null;
            made.copies = null;
            return made;
        } catch (CloneNotSupportedException e) {
            return this;
        }
    }

    public ConstantState getConstantState() {
        if (copies == null) {
            copies = new Copies(this);
        }
        return copies;
    }

    private int changingConfigurations;

    public void setChangingConfigurations(int configs) {
        changingConfigurations = configs;
    }

    public int getChangingConfigurations() {
        return changingConfigurations;
    }

    public void setAutoMirrored(boolean mirrored) {
    }

    public boolean isAutoMirrored() {
        return false;
    }

    /** 테마의 값을 입히기: 메아리의 그릴 것들은 테마를 보지 않는다. */
    public void applyTheme(android.content.res.Resources.Theme t) {
    }

    public boolean canApplyTheme() {
        return false;
    }

    /** 이 그릴 것의 윤곽: 자리 전체인 네모. */
    public void getOutline(android.graphics.Outline outline) {
        outline.setRect(getBounds());
        outline.setAlpha(0);
    }

    public void jumpToCurrentState() {
    }

    public void setHotspot(float x, float y) {
    }

    public void setHotspotBounds(int left, int top, int right, int bottom) {
    }

    public ColorFilter getColorFilter() {
        return null;
    }

    public Rect getDirtyBounds() {
        return getBounds();
    }

    public int getLayoutDirection() {
        return 0;
    }

    public boolean setLayoutDirection(int layoutDirection) {
        return false;
    }

    public void scheduleSelf(Runnable what, long when) {
        if (callback != null) {
            callback.scheduleDrawable(this, what, when);
        }
    }

    public void unscheduleSelf(Runnable what) {
        if (callback != null) {
            callback.unscheduleDrawable(this, what);
        }
    }

    /** XML에서 자기 값을 읽기. 앱이 가져온 그릴 것(AppCompat의 것 등)이 재정의한다. */
    public void inflate(android.content.res.Resources r, org.xmlpull.v1.XmlPullParser parser,
            android.util.AttributeSet attrs)
            throws org.xmlpull.v1.XmlPullParserException, java.io.IOException {
    }

    public void inflate(android.content.res.Resources r, org.xmlpull.v1.XmlPullParser parser,
            android.util.AttributeSet attrs, android.content.res.Resources.Theme theme)
            throws org.xmlpull.v1.XmlPullParserException, java.io.IOException {
        inflate(r, parser, attrs);
    }

    public Drawable getCurrent() {
        return this;
    }

    public android.graphics.Insets getOpticalInsets() {
        return android.graphics.Insets.NONE;
    }

    public boolean getPadding(Rect padding) {
        padding.set(0, 0, 0, 0);
        return false;
    }
}
