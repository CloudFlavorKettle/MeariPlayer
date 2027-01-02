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
    public Locale locale = Locale.getDefault();

    /** 베낀다. */
    public Configuration(Configuration other) {
        this();
        setTo(other);
    }

    public void setTo(Configuration other) {
        fontScale = other.fontScale;
        orientation = other.orientation;
        keyboard = other.keyboard;
        keyboardHidden = other.keyboardHidden;
        hardKeyboardHidden = other.hardKeyboardHidden;
        navigation = other.navigation;
        touchscreen = other.touchscreen;
        screenLayout = other.screenLayout;
        uiMode = other.uiMode;
        screenWidthDp = other.screenWidthDp;
        screenHeightDp = other.screenHeightDp;
        smallestScreenWidthDp = other.smallestScreenWidthDp;
        densityDpi = other.densityDpi;
        locale = other.locale;
    }

    public boolean equals(Configuration that) {
        return that != null && (that == this || diff(that) == 0);
    }

    @Override
    public boolean equals(Object that) {
        return that instanceof Configuration && equals((Configuration) that);
    }

    @Override
    public int hashCode() {
        return orientation * 31 + uiMode;
    }

    /** 다른 것과 달라진 항목들 (ActivityInfo.CONFIG_*). 메아리가 아는 항목만 가린다. */
    public int diff(Configuration other) {
        int changed = 0;
        if (other.fontScale != fontScale) {
            changed |= 0x40000000;
        }
        if (other.locale != null && !other.locale.equals(locale)) {
            changed |= 0x0004;
        }
        if (other.orientation != orientation) {
            changed |= 0x0080;
        }
        if (other.uiMode != uiMode) {
            changed |= 0x0200;
        }
        if (other.screenWidthDp != screenWidthDp || other.screenHeightDp != screenHeightDp) {
            changed |= 0x0400;
        }
        if (other.densityDpi != densityDpi) {
            changed |= 0x1000;
        }
        return changed;
    }

    public int getLayoutDirection() {
        return 0;
    }

    public Configuration() {
        int width = dev.meari.android.Host.windowWidth();
        int height = dev.meari.android.Host.windowHeight();
        orientation = width > height ? ORIENTATION_LANDSCAPE : ORIENTATION_PORTRAIT;
        screenWidthDp = width;
        screenHeightDp = height;
        smallestScreenWidthDp = Math.min(width, height);
        uiMode = dev.meari.android.Host.darkTheme() ? UI_MODE_NIGHT_YES : UI_MODE_NIGHT_NO;
    }

    public android.os.LocaleList getLocales() {
        return new android.os.LocaleList(locale != null ? locale : Locale.getDefault());
    }

    public void setLocale(Locale locale) {
        this.locale = locale;
    }

    public void setLocales(android.os.LocaleList locales) {
        if (locales != null && !locales.isEmpty()) {
            locale = locales.get(0);
        }
    }
}
