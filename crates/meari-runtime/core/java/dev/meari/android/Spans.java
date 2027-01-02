/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.android;

import android.text.Spanned;
import android.text.style.AbsoluteSizeSpan;
import android.text.style.BackgroundColorSpan;
import android.text.style.ClickableSpan;
import android.text.style.ForegroundColorSpan;
import android.text.style.TextAppearanceSpan;
import android.text.style.RelativeSizeSpan;
import android.text.style.StrikethroughSpan;
import android.text.style.UnderlineSpan;

/** 글에 붙은 꾸밈 가운데 메아리가 그릴 줄 아는 것을 런타임이 읽을 숫자들로 적는다. */
public final class Spans {
    private static final int COLOR = 1;
    private static final int BACKGROUND = 2;
    private static final int RELATIVE_SIZE = 3;
    private static final int ABSOLUTE_SIZE = 4;
    private static final int UNDERLINE = 5;
    private static final int STRIKE = 6;
    /** 링크 글자의 색. */
    private static final int LINK = 0xFF1565C0;

    private static boolean told;

    private Spans() {
    }

    /**
     * 꾸밈마다 숫자 넷(시작, 끝, 종류, 값)을 붙인 순서대로. 꾸밈 붙은 글이 아니면 null.
     */
    public static int[] describe(CharSequence text) {
        if (!(text instanceof Spanned)) {
            return null;
        }
        Spanned spanned = (Spanned) text;
        Object[] all = spanned.getSpans(0, spanned.length(), Object.class);
        int[] out = new int[all.length * 8];
        int count = 0;
        for (int i = 0; i < all.length; i++) {
            Object span = all[i];
            int start = spanned.getSpanStart(span);
            int end = spanned.getSpanEnd(span);
            int kind;
            int value = 0;
            if (span instanceof ForegroundColorSpan) {
                kind = COLOR;
                value = ((ForegroundColorSpan) span).getForegroundColor();
            } else if (span instanceof BackgroundColorSpan) {
                kind = BACKGROUND;
                value = ((BackgroundColorSpan) span).getBackgroundColor();
            } else if (span instanceof RelativeSizeSpan) {
                kind = RELATIVE_SIZE;
                value = Math.round(((RelativeSizeSpan) span).getSizeChange() * 1000);
            } else if (span instanceof AbsoluteSizeSpan) {
                kind = ABSOLUTE_SIZE;
                value = ((AbsoluteSizeSpan) span).getSize();
            } else if (span instanceof TextAppearanceSpan) {
                // 글자 모양 묶음: 그 가운데 색과 크기.
                TextAppearanceSpan look = (TextAppearanceSpan) span;
                if (look.getTextColor() != null) {
                    out[count++] = start;
                    out[count++] = end;
                    out[count++] = COLOR;
                    out[count++] = look.getTextColor().getDefaultColor();
                }
                if (look.getTextSize() <= 0) {
                    continue;
                }
                kind = ABSOLUTE_SIZE;
                value = look.getTextSize();
            } else if (span instanceof StrikethroughSpan) {
                kind = STRIKE;
            } else if (span instanceof UnderlineSpan) {
                kind = UNDERLINE;
            } else if (span instanceof ClickableSpan) {
                // 링크: 색과 밑줄 둘 다.
                out[count++] = start;
                out[count++] = end;
                out[count++] = COLOR;
                out[count++] = LINK;
                kind = UNDERLINE;
            } else {
                if (!told && span != null) {
                    told = true;
                    Host.notice("글자 꾸밈 " + span.getClass().getName()
                            + " (그릴 줄 아는 것은 글자색·바탕색·크기·밑줄·가운데 줄)");
                }
                continue;
            }
            out[count++] = start;
            out[count++] = end;
            out[count++] = kind;
            out[count++] = value;
        }
        int[] result = new int[count];
        System.arraycopy(out, 0, result, 0, count);
        return result;
    }
}
