/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 글꼴. 메아리는 창의 글꼴 하나만 쓰므로 종류와 굵기는 기억만 해 둔다. */
public class Typeface {
    public static final int NORMAL = 0;
    public static final int BOLD = 1;
    public static final int ITALIC = 2;
    public static final int BOLD_ITALIC = 3;
    public static final Typeface DEFAULT = new Typeface(NORMAL);
    public static final Typeface DEFAULT_BOLD = new Typeface(BOLD);
    public static final Typeface SANS_SERIF = new Typeface(NORMAL);
    public static final Typeface SERIF = new Typeface(NORMAL);
    public static final Typeface MONOSPACE = new Typeface(NORMAL);

    private final int style;

    private Typeface(int style) {
        this.style = style;
    }

    public int getStyle() {
        return style;
    }

    public final boolean isBold() {
        return (style & BOLD) != 0;
    }

    public final boolean isItalic() {
        return (style & ITALIC) != 0;
    }

    public static Typeface create(String familyName, int style) {
        return new Typeface(style);
    }

    public static Typeface create(Typeface family, int style) {
        return new Typeface(style);
    }

    /** 글꼴 묶음으로 글꼴 만들기 (폰의 숨은 메서드. 앱의 부품이 이름으로 찾아 부른다): 기본 글꼴을 준다. */
    public static Typeface createFromFamiliesWithDefault(FontFamily[] families) {
        dev.meari.android.Host.notice("Typeface.createFromFamiliesWithDefault (앱의 글꼴은 쓰지 않는다)");
        return DEFAULT;
    }

    public static Typeface createFromFamiliesWithDefault(FontFamily[] families, int weight, int italic) {
        return createFromFamiliesWithDefault(families);
    }

    public static Typeface createFromFamiliesWithDefault(FontFamily[] families, String fallbackName,
            int weight, int italic) {
        return createFromFamiliesWithDefault(families);
    }

    public static Typeface createFromFamilies(FontFamily[] families) {
        return createFromFamiliesWithDefault(families);
    }

    public static Typeface defaultFromStyle(int style) {
        return new Typeface(style);
    }

    public static Typeface createFromAsset(
            android.content.res.AssetManager assets, String path) {
        dev.meari.android.Host.notice("Typeface.createFromAsset (앱의 글꼴은 쓰지 않는다)");
        return DEFAULT;
    }

    public static Typeface createFromFile(String path) {
        return DEFAULT;
    }
}
