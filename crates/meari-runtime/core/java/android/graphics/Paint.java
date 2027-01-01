/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 그릴 때 쓰는 색과 굵기 같은 설정. */
public class Paint {
    public static final int ANTI_ALIAS_FLAG = 1;

    public enum Style {
        FILL, STROKE, FILL_AND_STROKE
    }

    public enum Align {
        LEFT, CENTER, RIGHT
    }

    private int color = 0xFF000000;
    private boolean antiAlias;
    private float textSize = 12.0f;
    private float strokeWidth;
    private Style style = Style.FILL;
    private Align textAlign = Align.LEFT;

    public Paint() {
    }

    public Paint(int flags) {
        antiAlias = (flags & ANTI_ALIAS_FLAG) != 0;
    }

    public Paint(Paint other) {
        set(other);
    }

    public void set(Paint other) {
        color = other.color;
        antiAlias = other.antiAlias;
        textSize = other.textSize;
        strokeWidth = other.strokeWidth;
        style = other.style;
        textAlign = other.textAlign;
    }

    public int getColor() {
        return color;
    }

    public void setColor(int color) {
        this.color = color;
    }

    public void setARGB(int a, int r, int g, int b) {
        color = (a << 24) | ((r & 0xFF) << 16) | ((g & 0xFF) << 8) | (b & 0xFF);
    }

    public int getAlpha() {
        return color >>> 24;
    }

    public void setAlpha(int alpha) {
        color = (alpha << 24) | (color & 0x00FFFFFF);
    }

    public boolean isAntiAlias() {
        return antiAlias;
    }

    public void setAntiAlias(boolean antiAlias) {
        this.antiAlias = antiAlias;
    }

    public float getTextSize() {
        return textSize;
    }

    public void setTextSize(float textSize) {
        this.textSize = textSize;
    }

    public float getStrokeWidth() {
        return strokeWidth;
    }

    public void setStrokeWidth(float strokeWidth) {
        this.strokeWidth = strokeWidth;
    }

    public Style getStyle() {
        return style;
    }

    public void setStyle(Style style) {
        this.style = style;
    }

    public Align getTextAlign() {
        return textAlign;
    }

    public void setTextAlign(Align textAlign) {
        this.textAlign = textAlign;
    }
}
