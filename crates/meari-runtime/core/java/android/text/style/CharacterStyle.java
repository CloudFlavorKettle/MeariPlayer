/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.style;

import android.text.TextPaint;

/** 글자 하나하나의 모습을 바꾸는 꾸밈의 바탕. */
public abstract class CharacterStyle {
    public abstract void updateDrawState(TextPaint tp);

    public static CharacterStyle wrap(CharacterStyle cs) {
        return cs;
    }

    public CharacterStyle getUnderlying() {
        return this;
    }
}
