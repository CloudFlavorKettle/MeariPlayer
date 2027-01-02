/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.graphics.Canvas;
import android.util.AttributeSet;
import dev.meari.android.Host;

/** 골라졌는지를 오른쪽에 표시하는 글자 뷰. 목록에서 고르는 항목에 쓰인다. */
public class CheckedTextView extends TextView implements Checkable {
    private boolean checked;
    /** 동그란 표시(하나 고르기)인가. 아니면 네모(여러 개 고르기). */
    private boolean round;

    public CheckedTextView(Context context) {
        super(context);
    }

    public CheckedTextView(Context context, AttributeSet attrs) {
        super(context, attrs);
        checked = "true".equals(Host.attr(attrs, "checked"));
    }

    public CheckedTextView(Context context, AttributeSet attrs, int defStyle) {
        this(context, attrs);
    }

    /** 메아리의 것: 표시의 모양을 정한다. */
    public void setRound(boolean round) {
        this.round = round;
    }

    public void setChecked(boolean checked) {
        if (this.checked != checked) {
            this.checked = checked;
            invalidate();
        }
    }

    public boolean isChecked() {
        return checked;
    }

    public void toggle() {
        setChecked(!checked);
    }

    @Override
    protected void onDraw(Canvas canvas) {
        float size = 18;
        float left = getWidth() - size - 12;
        float top = (getHeight() - size) / 2f;
        Host.drawMark(canvas, left, top, size, checked, round, isEnabled());
    }

    /** 표시의 그림을 바꾸라는 말: 표시는 메아리가 그리는 것 하나뿐이라 받기만 한다. */
    public void setCheckMarkDrawable(android.graphics.drawable.Drawable drawable) {
    }

    public void setCheckMarkDrawable(int resId) {
    }

    public android.graphics.drawable.Drawable getCheckMarkDrawable() {
        return null;
    }
}
