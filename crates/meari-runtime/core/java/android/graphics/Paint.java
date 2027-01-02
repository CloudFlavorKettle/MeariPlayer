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
        xfermode = other.xfermode;
        xferCode = other.xferCode;
        textScaleX = other.textScaleX;
        color = other.color;
        antiAlias = other.antiAlias;
        textSize = other.textSize;
        strokeWidth = other.strokeWidth;
        setStyle(other.style);
        setTextAlign(other.textAlign);
        filterBitmap = other.filterBitmap;
        dither = other.dither;
        colorFilter = other.colorFilter;
        tinted = other.tinted;
        tint = other.tint;
        shader = other.shader;
    }

    public int getColor() {
        return color;
    }

    /** 섞는 방식. OVERLAY는 덧칠로 그린다. */
    public Xfermode setXfermode(Xfermode xfermode) {
        this.xfermode = xfermode;
        xferCode = 0;
        if (xfermode instanceof PorterDuffXfermode) {
            PorterDuff.Mode mode = ((PorterDuffXfermode) xfermode).mode;
            // 런타임이 읽는 번호: 방식의 차례 + 1 (0은 보통의 덧칠).
            xferCode = mode.ordinal() + 1;
            if (mode == PorterDuff.Mode.OVERLAY) {
                dev.meari.android.Host.notice("Paint.setXfermode " + mode + " (덧칠로 그린다)");
            }
        }
        return xfermode;
    }

    public Xfermode getXfermode() {
        return xfermode;
    }

    private Xfermode xfermode;
    private int xferCode;

    /** 글자를 가로로 늘이기: 기억만 한다. */
    private float letterSpacing;

    /** 글자 사이 띄우기: 기억만 한다. */
    public void setLetterSpacing(float letterSpacing) {
        this.letterSpacing = letterSpacing;
    }

    public float getLetterSpacing() {
        return letterSpacing;
    }

    /** 글꼴의 축 값(굵기 등): 메아리의 글꼴에는 그런 축이 없어 못 했다고 답한다. */
    public boolean setFontVariationSettings(String fontVariationSettings) {
        return false;
    }

    public String getFontVariationSettings() {
        return null;
    }

    public void setFontFeatureSettings(String settings) {
    }

    public String getFontFeatureSettings() {
        return null;
    }

    public void setElegantTextHeight(boolean elegant) {
    }

    public boolean isElegantTextHeight() {
        return false;
    }

    public void setTextScaleX(float scaleX) {
        textScaleX = scaleX;
    }

    public float getTextScaleX() {
        return textScaleX;
    }

    private float textScaleX = 1.0f;

    /** 밑줄·가운데 줄·굵게 흉내: 기억만 한다. */
    public void setUnderlineText(boolean underlineText) {
        underline = underlineText;
    }

    public boolean isUnderlineText() {
        return underline;
    }

    public void setStrikeThruText(boolean strikeThruText) {
        strike = strikeThruText;
    }

    public boolean isStrikeThruText() {
        return strike;
    }

    private boolean underline;
    private boolean strike;

    /** 글꼴: 메아리는 글꼴을 바꾸지 못해서 기억만 한다. */
    public Typeface setTypeface(Typeface typeface) {
        this.typeface = typeface;
        return typeface;
    }

    public Typeface getTypeface() {
        return typeface;
    }

    private Typeface typeface;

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

    /** 표시들 가운데 메아리가 아는 것: 매끄럽게(1), 그림 부드럽게(2), 색 섞어 보이기(4). */
    public int getFlags() {
        return (antiAlias ? 1 : 0) | (filterBitmap ? 2 : 0) | (dither ? 4 : 0);
    }

    public void setFlags(int flags) {
        antiAlias = (flags & 1) != 0;
        filterBitmap = (flags & 2) != 0;
        dither = (flags & 4) != 0;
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

    public void setLinearText(boolean linearText) {
    }

    public boolean isLinearText() {
        return false;
    }

    private PathEffect pathEffect;

    /** 선을 꾸미는 효과(점선 등): 기억만 하고 선은 그대로 그린다. */
    public PathEffect setPathEffect(PathEffect effect) {
        if (effect != null) {
            dev.meari.android.Host.notice("Paint.setPathEffect");
        }
        pathEffect = effect;
        return effect;
    }

    public PathEffect getPathEffect() {
        return pathEffect;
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

    /** 글자 모양 다듬기: 글자는 창이 그리므로 기억하지 않는다. */
    public void setHinting(int mode) {
    }

    public int getHinting() {
        return 1;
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

    /** 글꼴의 치수: 글자의 밑줄 자리에서 위(음수)·아래(양수)로 얼마나 나가는지. */
    public static class FontMetrics {
        public float top;
        public float ascent;
        public float descent;
        public float bottom;
        public float leading;
    }

    public static class FontMetricsInt {
        public int top;
        public int ascent;
        public int descent;
        public int bottom;
        public int leading;

        @Override
        public String toString() {
            return "FontMetricsInt: top=" + top + " ascent=" + ascent + " descent=" + descent
                    + " bottom=" + bottom + " leading=" + leading;
        }
    }

    /** 런타임에는 글꼴이 없어서 치수는 글자 크기에서 어림한 값이다. */
    /**
     * 글을 에워싸는 네모 (글의 밑줄이 0이고 위쪽이 음수다). 런타임에는 글꼴이 없어서 어림값이다:
     * 너비는 measureText, 높이는 글자 크기의 0.8배 위로, 꼬리가 내려오는 글자가 있으면 0.2배 아래로.
     */
    public void getTextBounds(String text, int start, int end, Rect bounds) {
        String part = text.substring(start, end);
        if (part.length() == 0) {
            bounds.set(0, 0, 0, 0);
            return;
        }
        boolean tail = false;
        for (int i = 0; i < part.length(); i++) {
            if ("gjpqy,;()[]{}".indexOf(part.charAt(i)) >= 0) {
                tail = true;
            }
        }
        bounds.set(0, -Math.round(textSize * 0.8f), (int) Math.ceil(measureText(part)),
                tail ? Math.round(textSize * 0.2f) : 0);
    }

    public void getTextBounds(char[] text, int index, int count, Rect bounds) {
        getTextBounds(new String(text, index, count), 0, count, bounds);
    }

    public void getTextBounds(CharSequence text, int start, int end, Rect bounds) {
        getTextBounds(text.toString(), start, end, bounds);
    }

    public FontMetrics getFontMetrics() {
        FontMetrics metrics = new FontMetrics();
        getFontMetrics(metrics);
        return metrics;
    }

    /** 치수를 채우고 줄 사이의 거리를 돌려준다. */
    public float getFontMetrics(FontMetrics metrics) {
        if (metrics != null) {
            metrics.top = -0.9f * textSize;
            metrics.ascent = ascent();
            metrics.descent = descent();
            metrics.bottom = 0.25f * textSize;
            metrics.leading = 0;
        }
        return getFontSpacing();
    }

    public FontMetricsInt getFontMetricsInt() {
        FontMetricsInt metrics = new FontMetricsInt();
        getFontMetricsInt(metrics);
        return metrics;
    }

    public int getFontMetricsInt(FontMetricsInt metrics) {
        if (metrics != null) {
            metrics.top = Math.round(-0.9f * textSize);
            metrics.ascent = Math.round(ascent());
            metrics.descent = Math.round(descent());
            metrics.bottom = Math.round(0.25f * textSize);
            metrics.leading = 0;
        }
        return Math.round(getFontSpacing());
    }

    /** 한 줄의 높이 (어림값). */
    public float getFontSpacing() {
        return descent() - ascent();
    }

    public float measureText(CharSequence text, int start, int end) {
        return measureText(text.toString().substring(start, end));
    }

    public float measureText(String text, int start, int end) {
        return measureText(text.substring(start, end));
    }

    /** 글자의 밑줄 자리에서 위쪽 끝까지 (음수). */
    public float ascent() {
        return -0.8f * textSize;
    }

    /** 글자의 밑줄 자리에서 아래쪽 끝까지. */
    public float descent() {
        return 0.2f * textSize;
    }

    /** 뾰족한 꺾임을 얼마나 길게 둘지: 메아리는 꺾이는 곳을 언제나 둥글게 그린다. 기억만 한다. */
    private float strokeMiter = 4f;

    /** 색의 흐름. 런타임이 도형을 칠할 때 읽는다 (이름을 바꾸지 말 것). */
    private Shader shader;

    public Shader setShader(Shader shader) {
        this.shader = shader;
        return shader;
    }

    public Shader getShader() {
        return shader;
    }

    /** 글자 기울이기: 받기만 한다. */
    public void setTextSkewX(float skewX) {
    }

    /** 굵게 흉내 내기: 받기만 한다. */
    public void setFakeBoldText(boolean fakeBoldText) {
    }

    private ColorFilter colorFilter;
    private MaskFilter maskFilter;

    /** 가장자리를 바꾸는 거르개(흐리게 등). 기억만 한다. */
    /** 그림자: 기억만 하고 그리지 않는다. */
    public void setShadowLayer(float radius, float dx, float dy, int shadowColor) {
        if (radius > 0) {
            dev.meari.android.Host.notice("Paint.setShadowLayer");
        }
    }

    public void clearShadowLayer() {
    }

    public MaskFilter setMaskFilter(MaskFilter filter) {
        if (filter != null && maskFilter == null) {
            dev.meari.android.Host.notice("Paint.setMaskFilter");
        }
        maskFilter = filter;
        return filter;
    }

    public MaskFilter getMaskFilter() {
        return maskFilter;
    }

    /** 그림에 입힐 색이 있는가, 그 색. 런타임이 그림을 그릴 때 읽는다 (이름을 바꾸지 말 것). */
    private boolean tinted;
    private int tint;

    /**
     * 색 거르개. 그림(drawBitmap)을 그릴 때 "그림이 있는 곳을 이 색으로" 칠하는 것
     * (PorterDuffColorFilter의 SRC_IN·SRC_ATOP)만 따르고, 나머지는 기억만 한다.
     */
    public ColorFilter setColorFilter(ColorFilter filter) {
        colorFilter = filter;
        tinted = false;
        if (filter instanceof PorterDuffColorFilter) {
            PorterDuffColorFilter duff = (PorterDuffColorFilter) filter;
            PorterDuff.Mode mode = duff.mode();
            if (mode == PorterDuff.Mode.SRC_IN || mode == PorterDuff.Mode.SRC_ATOP) {
                tinted = true;
                tint = duff.color();
            }
        }
        return filter;
    }

    public ColorFilter getColorFilter() {
        return colorFilter;
    }

    public void setStrokeMiter(float miter) {
        strokeMiter = miter;
    }

    public float getStrokeMiter() {
        return strokeMiter;
    }
}
