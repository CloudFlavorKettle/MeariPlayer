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
    /** style과 textAlign의 순서 번호. 런타임이 그릴 때 읽는다. */
    private int styleCode;
    private int alignCode;
    private boolean filterBitmap;
    private boolean dither;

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
        setStyle(other.style);
        setTextAlign(other.textAlign);
        filterBitmap = other.filterBitmap;
        dither = other.dither;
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

    /** 선 끝의 모양. 메아리는 언제나 잘린 모양(BUTT)으로 그린다. */
    public enum Cap {
        BUTT,
        ROUND,
        SQUARE
    }

    /** 선이 꺾이는 곳의 모양. 메아리는 언제나 둥글게(ROUND) 그린다. */
    public enum Join {
        MITER,
        ROUND,
        BEVEL
    }

    private Cap cap = Cap.BUTT;
    private Join join = Join.MITER;

    public Cap getStrokeCap() {
        return cap;
    }

    public void setStrokeCap(Cap cap) {
        if (cap != Cap.BUTT) {
            dev.meari.android.Host.notice("Paint.setStrokeCap (선 끝은 언제나 잘린 모양)");
        }
        this.cap = cap;
    }

    public Join getStrokeJoin() {
        return join;
    }

    public void setStrokeJoin(Join join) {
        this.join = join;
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
        styleCode = style.ordinal();
    }

    public Align getTextAlign() {
        return textAlign;
    }

    public void setTextAlign(Align textAlign) {
        this.textAlign = textAlign;
        alignCode = textAlign.ordinal();
    }

    public boolean isFilterBitmap() {
        return filterBitmap;
    }

    /** 그림을 늘일 때 부드럽게 할지. 값만 기억한다 (늘일 때는 가까운 점을 그대로 쓴다). */
    public void setFilterBitmap(boolean filter) {
        filterBitmap = filter;
    }

    public boolean isDither() {
        return dither;
    }

    public void setDither(boolean dither) {
        this.dither = dither;
    }

    /**
     * 글자가 차지할 너비. 런타임에는 글꼴이 없어서 어림값이다: 영문·숫자는 글자 크기의
     * 절반, 그 밖의 글자(한글 등)는 글자 크기만큼으로 센다.
     */
    public float measureText(String text) {
        float width = 0;
        for (int i = 0; i < text.length(); i++) {
            width += text.charAt(i) < 0x80 ? textSize / 2 : textSize;
        }
        return width;
    }

    /** 글자의 밑줄 자리에서 위쪽 끝까지 (음수). */
    public float ascent() {
        return -0.8f * textSize;
    }

    /** 글자의 밑줄 자리에서 아래쪽 끝까지. */
    public float descent() {
        return 0.2f * textSize;
    }
}
