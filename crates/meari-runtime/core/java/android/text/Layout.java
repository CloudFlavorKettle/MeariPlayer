/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text;

import android.graphics.Canvas;
import android.graphics.Paint;
import android.widget.TextView;

/**
 * 글을 줄로 나눈 모양. 메아리는 글을 그릴 때에만 너비에 맞춰 접으므로, 여기서는 줄 바꿈
 * 글자로만 줄을 나눈다: 너비를 넘어 접힌 줄은 모른다. 줄의 높이와 글자의 가로 자리는 어림값이다.
 */
public abstract class Layout {
    public enum Alignment {
        ALIGN_NORMAL, ALIGN_OPPOSITE, ALIGN_CENTER
    }

    public static final int DIR_LEFT_TO_RIGHT = 1;
    public static final int DIR_RIGHT_TO_LEFT = -1;
    public static final int BREAK_STRATEGY_SIMPLE = 0;
    public static final int BREAK_STRATEGY_HIGH_QUALITY = 1;
    public static final int BREAK_STRATEGY_BALANCED = 2;
    public static final int HYPHENATION_FREQUENCY_NONE = 0;
    public static final int HYPHENATION_FREQUENCY_NORMAL = 1;
    public static final int HYPHENATION_FREQUENCY_FULL = 2;

    private final CharSequence text;
    private final TextPaint paint;
    private final int width;
    private final Alignment alignment;
    private final float spacingMult;
    private final float spacingAdd;

    protected Layout(
            CharSequence text, TextPaint paint, int width, Alignment align, float spacingMult,
            float spacingAdd) {
        this.text = text == null ? "" : text;
        this.paint = paint == null ? new TextPaint() : paint;
        this.width = width;
        this.alignment = align == null ? Alignment.ALIGN_NORMAL : align;
        this.spacingMult = spacingMult;
        this.spacingAdd = spacingAdd;
    }

    /** 글자 뷰의 지금 글로 만든 어림한 모양. 런타임이 부른다. */
    public static Layout forView(TextView view) {
        CharSequence text = view.getText();
        return new StaticLayout(
                text == null ? "" : text, view.getPaint(), view.getWidth(),
                Alignment.ALIGN_NORMAL, 1.0f, 0.0f, false);
    }

    public static float getDesiredWidth(CharSequence source, TextPaint paint) {
        return getDesiredWidth(source, 0, source.length(), paint);
    }

    public static float getDesiredWidth(
            CharSequence source, int start, int end, TextPaint paint) {
        float widest = 0;
        int from = start;
        for (int i = start; i <= end; i++) {
            if (i == end || source.charAt(i) == '\n') {
                widest = Math.max(widest, paint.measureText(source.subSequence(from, i).toString()));
                from = i + 1;
            }
        }
        return widest;
    }

    public final CharSequence getText() {
        return text;
    }

    public final TextPaint getPaint() {
        return paint;
    }

    public final int getWidth() {
        return width;
    }

    public int getEllipsizedWidth() {
        return width;
    }

    public final Alignment getAlignment() {
        return alignment;
    }

    public final float getSpacingMultiplier() {
        return spacingMult;
    }

    public final float getSpacingAdd() {
        return spacingAdd;
    }

    private int lineHeight() {
        return Math.max(1, Math.round(paint.getFontSpacing() * spacingMult + spacingAdd));
    }

    public int getLineCount() {
        int count = 1;
        for (int i = 0; i < text.length(); i++) {
            if (text.charAt(i) == '\n') {
                count++;
            }
        }
        return count;
    }

    public int getHeight() {
        return getLineCount() * lineHeight();
    }

    /** 그 줄이 글의 몇 번째 글자에서 시작하는지. 줄 수를 넘으면 글의 끝. */
    public int getLineStart(int line) {
        int at = 0;
        for (int i = 0; i < line; i++) {
            int next = indexOfNewline(at);
            if (next < 0) {
                return text.length();
            }
            at = next + 1;
        }
        return at;
    }

    private int indexOfNewline(int from) {
        for (int i = from; i < text.length(); i++) {
            if (text.charAt(i) == '\n') {
                return i;
            }
        }
        return -1;
    }

    /** 그 줄 다음 줄의 시작 (줄 바꿈 글자까지 넣은 끝). */
    public final int getLineEnd(int line) {
        return getLineStart(line + 1);
    }

    public int getLineVisibleEnd(int line) {
        int end = getLineEnd(line);
        return end > getLineStart(line) && end <= text.length() && text.charAt(end - 1) == '\n'
                ? end - 1
                : end;
    }

    public int getLineForOffset(int offset) {
        int line = 0;
        int limit = Math.min(offset, text.length());
        for (int i = 0; i < limit; i++) {
            if (text.charAt(i) == '\n') {
                line++;
            }
        }
        return line;
    }

    public int getLineForVertical(int vertical) {
        int line = vertical / lineHeight();
        return Math.max(0, Math.min(line, getLineCount() - 1));
    }

    public int getLineTop(int line) {
        return line * lineHeight();
    }

    public final int getLineBottom(int line) {
        return getLineTop(line + 1);
    }

    public final int getLineBaseline(int line) {
        return getLineTop(line) + Math.round(lineHeight() * 0.8f);
    }

    public final int getLineAscent(int line) {
        return -Math.round(lineHeight() * 0.8f);
    }

    public int getLineDescent(int line) {
        return lineHeight() + getLineAscent(line);
    }

    public int getTopPadding() {
        return 0;
    }

    public int getBottomPadding() {
        return 0;
    }

    private String lineText(int line) {
        return text.subSequence(getLineStart(line), getLineVisibleEnd(line)).toString();
    }

    public float getLineWidth(int line) {
        return paint.measureText(lineText(line));
    }

    public float getLineMax(int line) {
        return getLineWidth(line);
    }

    public float getLineLeft(int line) {
        float free = width - getLineWidth(line);
        switch (alignment) {
            case ALIGN_CENTER:
                return Math.max(0, free / 2);
            case ALIGN_OPPOSITE:
                return Math.max(0, free);
            default:
                return 0;
        }
    }

    public float getLineRight(int line) {
        return getLineLeft(line) + getLineWidth(line);
    }

    public int getParagraphDirection(int line) {
        return DIR_LEFT_TO_RIGHT;
    }

    public final Alignment getParagraphAlignment(int line) {
        return alignment;
    }

    public boolean isRtlCharAt(int offset) {
        return false;
    }

    public int getEllipsisCount(int line) {
        return 0;
    }

    public int getEllipsisStart(int line) {
        return 0;
    }

    /** 그 글자의 왼쪽 끝의 가로 자리. */
    public float getPrimaryHorizontal(int offset) {
        int line = getLineForOffset(offset);
        int start = getLineStart(line);
        int end = Math.max(start, Math.min(offset, getLineVisibleEnd(line)));
        return getLineLeft(line) + paint.measureText(text.subSequence(start, end).toString());
    }

    public float getSecondaryHorizontal(int offset) {
        return getPrimaryHorizontal(offset);
    }

    /** 그 줄에서 가로 자리에 가장 가까운 글자 사이. */
    public int getOffsetForHorizontal(int line, float horizontal) {
        int start = getLineStart(line);
        int end = getLineVisibleEnd(line);
        int best = start;
        float nearest = Float.MAX_VALUE;
        for (int i = start; i <= end; i++) {
            float distance = Math.abs(getPrimaryHorizontal(i) - horizontal);
            if (distance < nearest) {
                nearest = distance;
                best = i;
            }
        }
        return best;
    }

    public int getLineBounds(int line, android.graphics.Rect bounds) {
        if (bounds != null) {
            bounds.set(0, getLineTop(line), width, getLineBottom(line));
        }
        return getLineBaseline(line);
    }

    /** 줄마다 글을 그린다. 꾸밈(색, 크기)은 따르지 않는다. */
    public void draw(Canvas canvas) {
        Paint.Align before = paint.getTextAlign();
        paint.setTextAlign(Paint.Align.LEFT);
        int lines = getLineCount();
        for (int line = 0; line < lines; line++) {
            canvas.drawText(lineText(line), getLineLeft(line), getLineBaseline(line), paint);
        }
        paint.setTextAlign(before);
    }
}
