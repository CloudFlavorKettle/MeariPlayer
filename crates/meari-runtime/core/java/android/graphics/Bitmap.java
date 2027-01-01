/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 점으로 된 그림. 점들은 런타임이 쥐고 있다. */
public final class Bitmap {
    public enum Config {
        ALPHA_8, RGB_565, ARGB_4444, ARGB_8888
    }

    private Config config;
    private boolean recycled;

    private Bitmap() {
    }

    private native void nInit(int width, int height, int fill);

    private native void nCopyScaled(Bitmap source, int width, int height);

    private static void checkSize(int width, int height) {
        if (width <= 0 || height <= 0) {
            throw new IllegalArgumentException("width and height must be > 0");
        }
    }

    /** 빈 그림을 만든다. 비치는 곳이 없는 종류(RGB_565)는 검정, 나머지는 투명으로 시작한다. */
    public static Bitmap createBitmap(int width, int height, Config config) {
        checkSize(width, height);
        if (config == null) {
            throw new NullPointerException("config");
        }
        Bitmap bitmap = new Bitmap();
        bitmap.config = config;
        bitmap.nInit(width, height, config == Config.RGB_565 ? 0xFF000000 : 0);
        return bitmap;
    }

    /** 같은 내용의 새 그림. */
    public static Bitmap createBitmap(Bitmap source) {
        return createScaledBitmap(source, source.getWidth(), source.getHeight(), false);
    }

    /** 크기를 바꾼 새 그림. 늘일 때는 가까운 점을 그대로 쓴다 (filter는 보지 않는다). */
    public static Bitmap createScaledBitmap(Bitmap source, int width, int height,
            boolean filter) {
        checkSize(width, height);
        Bitmap bitmap = new Bitmap();
        bitmap.config = source.config;
        bitmap.nCopyScaled(source, width, height);
        return bitmap;
    }

    public Bitmap copy(Config config, boolean mutable) {
        Bitmap bitmap = createBitmap(this);
        bitmap.config = config;
        return bitmap;
    }

    public native int getWidth();

    public native int getHeight();

    /** (x, y)의 색 (0xAARRGGBB). */
    public native int getPixel(int x, int y);

    public native void setPixel(int x, int y, int color);

    /** 전체를 한 색으로 바꾼다. */
    public native void eraseColor(int color);

    public Config getConfig() {
        return config;
    }

    public boolean hasAlpha() {
        return config != Config.RGB_565;
    }

    public boolean isMutable() {
        return true;
    }

    /** 다 썼다고 알린다. 쓰레기 수집이 아직 없어서 표시만 해 둔다. */
    public void recycle() {
        recycled = true;
    }

    public boolean isRecycled() {
        return recycled;
    }
}
