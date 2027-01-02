/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 색(0xAARRGGBB)을 다루는 도우미. */
public class Color {
    public static final int BLACK = 0xFF000000;
    public static final int DKGRAY = 0xFF444444;
    public static final int GRAY = 0xFF888888;
    public static final int LTGRAY = 0xFFCCCCCC;
    public static final int WHITE = 0xFFFFFFFF;
    public static final int RED = 0xFFFF0000;
    public static final int GREEN = 0xFF00FF00;
    public static final int BLUE = 0xFF0000FF;
    public static final int YELLOW = 0xFFFFFF00;
    public static final int CYAN = 0xFF00FFFF;
    public static final int MAGENTA = 0xFFFF00FF;
    public static final int TRANSPARENT = 0;

    public static int alpha(int color) {
        return color >>> 24;
    }

    public static int red(int color) {
        return (color >> 16) & 0xFF;
    }

    public static int green(int color) {
        return (color >> 8) & 0xFF;
    }

    public static int blue(int color) {
        return color & 0xFF;
    }

    public static int rgb(int red, int green, int blue) {
        return 0xFF000000 | (red << 16) | (green << 8) | blue;
    }

    /** 색상(0~360)·채도·밝기(0~1)를 색으로. */
    public static int HSVToColor(float[] hsv) {
        return HSVToColor(0xFF, hsv);
    }

    public static int HSVToColor(int alpha, float[] hsv) {
        float h = ((hsv[0] % 360f) + 360f) % 360f / 60f;
        float s = Math.max(0f, Math.min(1f, hsv[1]));
        float v = Math.max(0f, Math.min(1f, hsv[2]));
        int sector = (int) h;
        float f = h - sector;
        float p = v * (1f - s);
        float q = v * (1f - s * f);
        float t = v * (1f - s * (1f - f));
        float r;
        float g;
        float b;
        switch (sector) {
            case 0: r = v; g = t; b = p; break;
            case 1: r = q; g = v; b = p; break;
            case 2: r = p; g = v; b = t; break;
            case 3: r = p; g = q; b = v; break;
            case 4: r = t; g = p; b = v; break;
            default: r = v; g = p; b = q; break;
        }
        return argb(alpha, Math.round(r * 255f), Math.round(g * 255f), Math.round(b * 255f));
    }

    /** 색을 색상(0~360)·채도·밝기(0~1)로. */
    public static void colorToHSV(int color, float[] hsv) {
        float r = ((color >> 16) & 0xFF) / 255f;
        float g = ((color >> 8) & 0xFF) / 255f;
        float b = (color & 0xFF) / 255f;
        float max = Math.max(r, Math.max(g, b));
        float min = Math.min(r, Math.min(g, b));
        float delta = max - min;
        float h;
        if (delta == 0f) {
            h = 0f;
        } else if (max == r) {
            h = ((g - b) / delta) % 6f;
        } else if (max == g) {
            h = (b - r) / delta + 2f;
        } else {
            h = (r - g) / delta + 4f;
        }
        h *= 60f;
        hsv[0] = h < 0f ? h + 360f : h;
        hsv[1] = max == 0f ? 0f : delta / max;
        hsv[2] = max;
    }

    public static int argb(int alpha, int red, int green, int blue) {
        return (alpha << 24) | (red << 16) | (green << 8) | blue;
    }

    /** "#RRGGBB", "#AARRGGBB" 또는 색 이름을 색으로 바꾼다. */
    public static int parseColor(String text) {
        if (text.length() > 0 && text.charAt(0) == '#') {
            long value;
            try {
                value = Long.parseLong(text.substring(1), 16);
            } catch (NumberFormatException e) {
                throw new IllegalArgumentException("Unknown color");
            }
            if (text.length() == 7) {
                return (int) (value | 0xFF000000L);
            }
            if (text.length() == 9) {
                return (int) value;
            }
            throw new IllegalArgumentException("Unknown color");
        }
        String[] names = {"black", "darkgray", "gray", "lightgray", "white", "red", "green",
                "blue", "yellow", "cyan", "magenta"};
        int[] colors = {BLACK, DKGRAY, GRAY, LTGRAY, WHITE, RED, GREEN, BLUE, YELLOW, CYAN,
                MAGENTA};
        for (int i = 0; i < names.length; i++) {
            if (names[i].equalsIgnoreCase(text)) {
                return colors[i];
            }
        }
        throw new IllegalArgumentException("Unknown color");
    }

    /** 색의 밝기 (0 = 검정, 1 = 하양). 눈이 느끼는 밝기에 맞춘 공식(sRGB)이다. */
    public static float luminance(int color) {
        double r = linear(red(color) / 255.0);
        double g = linear(green(color) / 255.0);
        double b = linear(blue(color) / 255.0);
        return (float) (0.2126 * r + 0.7152 * g + 0.0722 * b);
    }

    private static double linear(double channel) {
        return channel <= 0.04045 ? channel / 12.92 : Math.pow((channel + 0.055) / 1.055, 2.4);
    }
}
