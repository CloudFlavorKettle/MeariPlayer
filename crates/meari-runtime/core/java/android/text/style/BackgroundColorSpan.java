/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.style;

import android.text.TextPaint;

/** 글자 뒤의 바탕색. */
public class BackgroundColorSpan extends CharacterStyle implements UpdateAppearance {
    private final int color;

    public BackgroundColorSpan(int color) {
        this.color = color;
    }

    public int getBackgroundColor() {
        return color;
    }

    @Override
    public void updateDrawState(TextPaint tp) {
        tp.bgColor = color;
    }
}
