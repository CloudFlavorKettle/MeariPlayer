/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.fonts;

/** 글꼴의 굵기·너비 같은 축 하나의 값. 메아리는 앱의 글꼴을 쓰지 않아 값만 담는다. */
public final class FontVariationAxis {
    private final String tag;
    private final float value;

    public FontVariationAxis(String tagString, float styleValue) {
        if (tagString == null || tagString.length() != 4) {
            throw new IllegalArgumentException("Illegal tag pattern: " + tagString);
        }
        tag = tagString;
        value = styleValue;
    }

    public String getTag() {
        return tag;
    }

    public float getStyleValue() {
        return value;
    }

    /** "'wght' 700, 'wdth' 80" 같은 글을 읽는다. 비어 있으면 null. */
    public static FontVariationAxis[] fromFontVariationSettings(String settings) {
        if (settings == null || settings.trim().length() == 0) {
            return null;
        }
        String[] parts = settings.split(",");
        java.util.ArrayList<FontVariationAxis> axes = new java.util.ArrayList<FontVariationAxis>();
        for (int i = 0; i < parts.length; i++) {
            String part = parts[i].trim();
            if (part.length() < 7 || (part.charAt(0) != '\'' && part.charAt(0) != '"')) {
                throw new IllegalArgumentException("Tag should be wrapped with single or double quote: " + settings);
            }
            try {
                axes.add(new FontVariationAxis(part.substring(1, 5),
                        Float.parseFloat(part.substring(6).trim())));
            } catch (NumberFormatException e) {
                throw new IllegalArgumentException("Failed to parse float string: " + settings);
            }
        }
        return axes.toArray(new FontVariationAxis[axes.size()]);
    }

    public static String toFontVariationSettings(FontVariationAxis[] axes) {
        if (axes == null) {
            return "";
        }
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < axes.length; i++) {
            if (i > 0) {
                out.append(',');
            }
            out.append(axes[i]);
        }
        return out.toString();
    }

    @Override
    public String toString() {
        return "'" + tag + "' " + value;
    }
}
