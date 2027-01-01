/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.graphics.Canvas;
import android.util.AttributeSet;
import dev.meari.android.Host;

/** 여럿 가운데 하나를 고르는 동그란 버튼. 이미 켜진 것은 눌러도 꺼지지 않는다. */
public class RadioButton extends CompoundButton {
    public RadioButton(Context context) {
        super(context);
    }

    public RadioButton(Context context, AttributeSet attrs) {
        super(context, attrs);
    }

    public RadioButton(Context context, AttributeSet attrs, int defStyle) {
        super(context, attrs, defStyle);
    }

    @Override
    public void toggle() {
        if (!isChecked()) {
            super.toggle();
        }
    }

    @Override
    void drawMark(Canvas canvas, float left, float top, float size) {
        Host.drawMark(canvas, left, top, size, isChecked(), true, isEnabled());
    }
}
