/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.util.AttributeSet;
import dev.meari.android.Host;

/** 켜짐·꺼짐에 따라 글자가 바뀌는 버튼. 켜지면 아래쪽에 줄이 그어진다. */
public class ToggleButton extends CompoundButton {
    private CharSequence textOn = "ON";
    private CharSequence textOff = "OFF";

    public ToggleButton(Context context) {
        super(context);
        sync();
    }

    public ToggleButton(Context context, AttributeSet attrs) {
        super(context, attrs);
        String on = Host.attr(attrs, "textOn");
        String off = Host.attr(attrs, "textOff");
        if (on != null) {
            textOn = on;
        }
        if (off != null) {
            textOff = off;
        }
        sync();
    }

    public ToggleButton(Context context, AttributeSet attrs, int defStyle) {
        this(context, attrs);
    }

    /** 보통 버튼의 모습을 그대로 쓴다. */
    @Override
    void plain() {
    }

    /** 표시가 없다: 여백에 더할 것도 없다. */
    @Override
    int markWidth() {
        return 0;
    }

    private void sync() {
        setText(isChecked() ? textOn : textOff);
    }

    @Override
    public void setChecked(boolean checked) {
        super.setChecked(checked);
        sync();
    }

    public CharSequence getTextOn() {
        return textOn;
    }

    public void setTextOn(CharSequence textOn) {
        this.textOn = textOn;
        sync();
    }

    public CharSequence getTextOff() {
        return textOff;
    }

    public void setTextOff(CharSequence textOff) {
        this.textOff = textOff;
        sync();
    }

    @Override
    protected void onDraw(Canvas canvas) {
        Paint paint = new Paint();
        paint.setColor(isChecked() ? Host.accentColor() : Host.dividerColor());
        canvas.drawRect(10, getHeight() - 9, getWidth() - 10, getHeight() - 5, paint);
    }
}
