/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.style;

import android.text.TextPaint;

/** 가운데 줄(취소선). */
public class StrikethroughSpan extends CharacterStyle implements UpdateAppearance {
    public StrikethroughSpan() {
    }

    @Override
    public void updateDrawState(TextPaint tp) {
    }
}
