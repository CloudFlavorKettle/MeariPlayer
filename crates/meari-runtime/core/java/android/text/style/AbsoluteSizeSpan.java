/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.style;

import android.text.TextPaint;

/** 글자 크기를 정해진 값으로. 메아리에서는 1dp = 1픽셀이라 단위를 가리지 않는다. */
public class AbsoluteSizeSpan extends MetricAffectingSpan {
    private final int size;
    private final boolean dip;

    public AbsoluteSizeSpan(int size) {
        this(size, false);
    }

    public AbsoluteSizeSpan(int size, boolean dip) {
        this.size = size;
        this.dip = dip;
    }

    public int getSize() {
        return size;
    }

    public boolean getDip() {
        return dip;
    }

    @Override
    public void updateDrawState(TextPaint tp) {
        tp.setTextSize(size);
    }

    @Override
    public void updateMeasureState(TextPaint tp) {
        tp.setTextSize(size);
    }
}
