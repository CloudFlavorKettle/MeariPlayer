/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.style;

import android.content.Context;
import android.content.res.ColorStateList;
import android.content.res.TypedArray;
import android.text.TextPaint;

/**
 * 글자 모양 묶음(스타일)을 글의 일부에 입힌다. 메아리는 그 가운데 글자색과 크기만 그린다
 * (글꼴과 굵기는 기억만 한다).
 */
public class TextAppearanceSpan extends MetricAffectingSpan {
    private final String family;
    private final int style;
    private final int size;
    private final ColorStateList color;
    private final ColorStateList linkColor;

    public TextAppearanceSpan(Context context, int appearance) {
        this(context, appearance, -1);
    }

    public TextAppearanceSpan(Context context, int appearance, int colorList) {
        int foundSize = -1;
        ColorStateList foundColor = null;
        if (context != null && appearance != 0) {
            // 번호가 작은 것부터: textSize, textColor.
            TypedArray values = context.obtainStyledAttributes(appearance,
                    new int[] {android.R.attr.textSize, android.R.attr.textColor});
            foundSize = values.getDimensionPixelSize(0, -1);
            foundColor = values.getColorStateList(1);
            values.recycle();
        }
        this.family = null;
        this.style = 0;
        this.size = foundSize;
        this.color = foundColor;
        this.linkColor = null;
    }

    public TextAppearanceSpan(String family, int style, int size, ColorStateList color,
            ColorStateList linkColor) {
        this.family = family;
        this.style = style;
        this.size = size;
        this.color = color;
        this.linkColor = linkColor;
    }

    public String getFamily() {
        return family;
    }

    public ColorStateList getTextColor() {
        return color;
    }

    public ColorStateList getLinkTextColor() {
        return linkColor;
    }

    /** 글자 크기(픽셀). 정해지지 않았으면 -1. */
    public int getTextSize() {
        return size;
    }

    public int getTextStyle() {
        return style;
    }

    @Override
    public void updateDrawState(TextPaint tp) {
        updateMeasureState(tp);
        if (color != null) {
            tp.setColor(color.getDefaultColor());
        }
    }

    @Override
    public void updateMeasureState(TextPaint tp) {
        if (size > 0) {
            tp.setTextSize(size);
        }
    }
}
