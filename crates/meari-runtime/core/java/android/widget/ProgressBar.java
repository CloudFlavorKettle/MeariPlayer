/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.util.AttributeSet;
import android.view.View;
import dev.meari.android.Host;

/**
 * 일이 얼마나 되었는지 보여 주는 막대. 끝을 모르는 것(indeterminate)은 돌지 않고
 * 막대 가운데 토막만 칠해 보여 준다.
 */
public class ProgressBar extends View {
    private int max = 100;
    private int progress;
    private int secondary;
    private boolean indeterminate;

    public ProgressBar(Context context) {
        super(context);
        indeterminate = true;
        size();
    }

    public ProgressBar(Context context, AttributeSet attrs) {
        super(context, attrs);
        String text = Host.attr(attrs, "max");
        if (text != null) {
            max = Integer.parseInt(text);
        }
        text = Host.attr(attrs, "progress");
        if (text != null) {
            progress = clamp(Integer.parseInt(text));
        }
        String style = Host.attr(attrs, "style");
        indeterminate = "true".equals(Host.attr(attrs, "indeterminate"))
                || (Host.attr(attrs, "indeterminate") == null && text == null
                        && Host.attr(attrs, "max") == null && !(this instanceof SeekBar));
        size();
    }

    public ProgressBar(Context context, AttributeSet attrs, int defStyle) {
        this(context, attrs);
    }

    void size() {
        setMinimumHeight(24);
        setMinimumWidth(48);
    }

    private int clamp(int value) {
        return Math.max(0, Math.min(max, value));
    }

    public synchronized void setProgress(int progress) {
        int clamped = clamp(progress);
        if (clamped != this.progress) {
            this.progress = clamped;
            postInvalidate();
            onProgressChanged(false);
        }
    }

    /** 사용자가 끌어서 바꿨다. */
    void setProgressFromUser(int progress) {
        int clamped = clamp(progress);
        if (clamped != this.progress) {
            this.progress = clamped;
            invalidate();
            onProgressChanged(true);
        }
    }

    void onProgressChanged(boolean fromUser) {
    }

    public synchronized int getProgress() {
        return indeterminate ? 0 : progress;
    }

    public synchronized void setSecondaryProgress(int secondary) {
        this.secondary = clamp(secondary);
        postInvalidate();
    }

    public synchronized int getSecondaryProgress() {
        return secondary;
    }

    /** 가장 작은 값: 0만 된다 (다른 값은 받기만 한다). */
    public synchronized void setMin(int min) {
        if (min != 0) {
            Host.notice("ProgressBar.setMin(" + min + ")");
        }
    }

    public synchronized int getMin() {
        return 0;
    }

    public synchronized void setMax(int max) {
        this.max = Math.max(0, max);
        progress = clamp(progress);
        postInvalidate();
    }

    public synchronized int getMax() {
        return max;
    }

    public final synchronized void incrementProgressBy(int diff) {
        setProgress(progress + diff);
    }

    public synchronized void setIndeterminate(boolean indeterminate) {
        this.indeterminate = indeterminate;
        postInvalidate();
    }

    // 막대의 그림을 앱이 정하는 것: 메아리는 막대를 스스로 그리므로 기억만 한다.
    private android.graphics.drawable.Drawable progressDrawable;
    private android.graphics.drawable.Drawable indeterminateDrawable;

    public void setProgressDrawable(android.graphics.drawable.Drawable d) {
        progressDrawable = d;
    }

    public android.graphics.drawable.Drawable getProgressDrawable() {
        return progressDrawable;
    }

    public void setIndeterminateDrawable(android.graphics.drawable.Drawable d) {
        indeterminateDrawable = d;
    }

    public android.graphics.drawable.Drawable getIndeterminateDrawable() {
        return indeterminateDrawable;
    }

    public void setInterpolator(android.content.Context context, int resID) {
    }

    public void setInterpolator(android.view.animation.Interpolator interpolator) {
    }

    public synchronized boolean isIndeterminate() {
        return indeterminate;
    }

    /** 막대가 그려지는 가로 범위. */
    float trackLeft() {
        return 8;
    }

    float trackRight() {
        return getWidth() - 8;
    }

    float fraction() {
        return max <= 0 ? 0 : (float) progress / max;
    }

    @Override
    protected void onDraw(Canvas canvas) {
        float middle = getHeight() / 2f;
        float left = trackLeft();
        float right = trackRight();
        Paint paint = new Paint();
        paint.setColor(Host.dividerColor());
        canvas.drawRect(left, middle - 2, right, middle + 2, paint);
        paint.setColor(Host.accentColor());
        if (indeterminate) {
            float third = (right - left) / 3;
            canvas.drawRect(left + third, middle - 2, right - third, middle + 2, paint);
        } else {
            canvas.drawRect(left, middle - 2, left + (right - left) * fraction(), middle + 2, paint);
        }
    }

    // 막대에 색 입히기: 메아리의 막대는 제 색으로 그려진다. 받기만 한다.
    public void setProgressTintList(android.content.res.ColorStateList tint) {
    }

    public void setProgressBackgroundTintList(android.content.res.ColorStateList tint) {
    }

    public void setIndeterminateTintList(android.content.res.ColorStateList tint) {
    }
}
