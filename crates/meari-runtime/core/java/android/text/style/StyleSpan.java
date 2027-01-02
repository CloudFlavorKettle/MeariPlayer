/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.style;

import android.text.TextPaint;

/** 굵게·기울임. 메아리는 글꼴을 바꾸지 못해서 기억만 한다. */
public class StyleSpan extends MetricAffectingSpan {
    private final int style;

    public StyleSpan(int style) {
        this.style = style;
    }

    public int getStyle() {
        return style;
    }

    @Override
    public void updateDrawState(TextPaint tp) {
    }

    @Override
    public void updateMeasureState(TextPaint tp) {
    }
}
