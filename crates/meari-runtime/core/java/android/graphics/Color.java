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
}
