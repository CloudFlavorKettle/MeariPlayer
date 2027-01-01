/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.util;

/** 화면의 크기와 밀도. 메아리에서 화면은 앱의 창이고, 밀도는 아직 항상 1배(160dpi)다. */
public class DisplayMetrics {
    public static final int DENSITY_DEFAULT = 160;

    public float density = 1.0f;
    public int densityDpi = DENSITY_DEFAULT;
    public float scaledDensity = 1.0f;
    public int widthPixels;
    public int heightPixels;
    public float xdpi = DENSITY_DEFAULT;
    public float ydpi = DENSITY_DEFAULT;

    public DisplayMetrics() {
    }

    public void setTo(DisplayMetrics other) {
        density = other.density;
        densityDpi = other.densityDpi;
        scaledDensity = other.scaledDensity;
        widthPixels = other.widthPixels;
        heightPixels = other.heightPixels;
        xdpi = other.xdpi;
        ydpi = other.ydpi;
    }

    @Override
    public String toString() {
        return "DisplayMetrics{density=" + density + ", width=" + widthPixels
                + ", height=" + heightPixels + "}";
    }
}
