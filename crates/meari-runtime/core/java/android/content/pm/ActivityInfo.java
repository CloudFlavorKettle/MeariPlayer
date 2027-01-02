/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.pm;

import android.os.Bundle;

/** 매니페스트에 적힌 화면(Activity) 하나에 대한 것. 메아리가 아는 것은 이름과 적어 둔 값들뿐이다. */
public class ActivityInfo {
    public static final int SCREEN_ORIENTATION_UNSPECIFIED = -1;
    public static final int SCREEN_ORIENTATION_LANDSCAPE = 0;
    public static final int SCREEN_ORIENTATION_PORTRAIT = 1;

    public String name;
    public String packageName;
    /** `<meta-data>`로 적어 둔 값들. 물을 때 GET_META_DATA를 주지 않았으면 null. */
    public Bundle metaData;
    public ApplicationInfo applicationInfo;
    public int screenOrientation = SCREEN_ORIENTATION_UNSPECIFIED;

    public static final int CONFIG_MCC = 0x0001;
    public static final int CONFIG_MNC = 0x0002;
    public static final int CONFIG_LOCALE = 0x0004;
    public static final int CONFIG_TOUCHSCREEN = 0x0008;
    public static final int CONFIG_KEYBOARD = 0x0010;
    public static final int CONFIG_KEYBOARD_HIDDEN = 0x0020;
    public static final int CONFIG_NAVIGATION = 0x0040;
    public static final int CONFIG_ORIENTATION = 0x0080;
    public static final int CONFIG_SCREEN_LAYOUT = 0x0100;
    public static final int CONFIG_UI_MODE = 0x0200;
    public static final int CONFIG_SCREEN_SIZE = 0x0400;
    public static final int CONFIG_SMALLEST_SCREEN_SIZE = 0x0800;
    public static final int CONFIG_DENSITY = 0x1000;
    public static final int CONFIG_LAYOUT_DIRECTION = 0x2000;
    public static final int CONFIG_FONT_SCALE = 0x40000000;

    // 아래 값들은 매니페스트에서 읽지 않는다: 언제나 0이다.
    /** 화면이 스스로 다루겠다고 한 바뀜들. 메아리에서는 설정이 바뀌는 일이 없다. */
    public int configChanges;
    public int theme;
    public int flags;
    public int launchMode;
    public int softInputMode;
    public int uiOptions;
    public int labelRes;
    public int icon;
    public String parentActivityName;
    public String processName;
    public boolean exported;
    public boolean enabled = true;

    public int getThemeResource() {
        return theme;
    }
}
