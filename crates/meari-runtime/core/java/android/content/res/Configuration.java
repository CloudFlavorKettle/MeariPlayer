/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.res;

import java.util.Locale;

/** 기기의 상태(화면 방향, 글자 크기 배율 등). 앱 창은 가로로 넓으면 가로 방향이다. */
public final class Configuration {
    public static final int ORIENTATION_UNDEFINED = 0;
    public static final int ORIENTATION_PORTRAIT = 1;
    public static final int ORIENTATION_LANDSCAPE = 2;
    public static final int KEYBOARD_QWERTY = 2;
    public static final int KEYBOARDHIDDEN_NO = 1;
    public static final int HARDKEYBOARDHIDDEN_NO = 1;
    public static final int NAVIGATION_NONAV = 1;
    public static final int TOUCHSCREEN_FINGER = 3;
    public static final int SCREENLAYOUT_SIZE_MASK = 0x0f;
    public static final int SCREENLAYOUT_SIZE_NORMAL = 2;
    public static final int UI_MODE_NIGHT_MASK = 0x30;
    public static final int UI_MODE_NIGHT_NO = 0x10;
    public static final int UI_MODE_NIGHT_YES = 0x20;

    public float fontScale = 1.0f;
    public int orientation = ORIENTATION_PORTRAIT;
    public int keyboard = KEYBOARD_QWERTY;
    public int keyboardHidden = KEYBOARDHIDDEN_NO;
    public int hardKeyboardHidden = HARDKEYBOARDHIDDEN_NO;
    public int navigation = NAVIGATION_NONAV;
    public int touchscreen = TOUCHSCREEN_FINGER;
    public int screenLayout = SCREENLAYOUT_SIZE_NORMAL;
    public int uiMode = UI_MODE_NIGHT_NO;
    public int screenWidthDp;
    public int screenHeightDp;
    public int smallestScreenWidthDp;
    public int densityDpi = 160;
    public Locale locale;

    public Configuration() {
        int width = dev.meari.android.Host.windowWidth();
        int height = dev.meari.android.Host.windowHeight();
        orientation = width > height ? ORIENTATION_LANDSCAPE : ORIENTATION_PORTRAIT;
        screenWidthDp = width;
        screenHeightDp = height;
        smallestScreenWidthDp = Math.min(width, height);
        uiMode = dev.meari.android.Host.darkTheme() ? UI_MODE_NIGHT_YES : UI_MODE_NIGHT_NO;
    }
}
