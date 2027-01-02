/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.RectF;
import android.util.AttributeSet;
import dev.meari.android.Host;

/** 옆으로 밀어 켜고 끄는 모양의 스위치. 누르면 바뀐다. */
public class Switch extends CompoundButton {
    public Switch(Context context) {
        super(context);
    }

    public Switch(Context context, AttributeSet attrs) {
        super(context, attrs);
    }

    public Switch(Context context, AttributeSet attrs, int defStyle) {
        super(context, attrs, defStyle);
    }

    @Override
    int markWidth() {
        return 40;
    }

    public void setTextOn(CharSequence textOn) {
    }

    public void setTextOff(CharSequence textOff) {
    }

    @Override
    protected void onDraw(Canvas canvas) {
        float top = (getHeight() - 20) / 2f;
        canvas.save();
        canvas.translate(markLeft - 6, 0);
        Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        paint.setColor(isChecked() ? Host.accentColor() : Host.dividerColor());
        paint.setAlpha(isChecked() ? 128 : 255);
        canvas.drawRoundRect(new RectF(6, top + 3, 46, top + 17), 7, 7, paint);
        paint.setColor(isChecked() ? Host.accentColor() : Host.dimTextColor());
        paint.setAlpha(255);
        canvas.drawCircle(isChecked() ? 36 : 16, top + 10, 10, paint);
        canvas.restore();
    }

    // 손잡이와 길의 색 입히기: 메아리의 단추는 제 모양대로 그려진다. 받기만 한다.
    public void setThumbTintList(android.content.res.ColorStateList tint) {
    }

    public void setTrackTintList(android.content.res.ColorStateList tint) {
    }
}
