/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.style;

import android.text.TextPaint;

/** 글자 크기를 몇 배로. */
public class RelativeSizeSpan extends MetricAffectingSpan {
    private final float proportion;

    public RelativeSizeSpan(float proportion) {
        this.proportion = proportion;
    }

    public float getSizeChange() {
        return proportion;
    }

    @Override
    public void updateDrawState(TextPaint tp) {
        tp.setTextSize(tp.getTextSize() * proportion);
    }

    @Override
    public void updateMeasureState(TextPaint tp) {
        tp.setTextSize(tp.getTextSize() * proportion);
    }
}
