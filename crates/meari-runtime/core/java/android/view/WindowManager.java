/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

/** Context.getSystemService("window")로 얻는다. */
public interface WindowManager {
    Display getDefaultDisplay();

    /** 창에 바라는 것들. 메아리에서 창의 꾸밈은 윈도우의 것이라 값은 기억만 한다. */
    class LayoutParams extends ViewGroup.LayoutParams {
        public static final int FLAG_KEEP_SCREEN_ON = 0x00000080;
        public static final int FLAG_FULLSCREEN = 0x00000400;
        public static final int FLAG_LAYOUT_NO_LIMITS = 0x00000200;
        public static final int FLAG_SECURE = 0x00002000;
        public static final int FLAG_DRAWS_SYSTEM_BAR_BACKGROUNDS = 0x80000000;
        public static final int SOFT_INPUT_ADJUST_RESIZE = 0x10;
        public static final int SOFT_INPUT_STATE_ALWAYS_HIDDEN = 3;
        public static final int SOFT_INPUT_STATE_ALWAYS_VISIBLE = 5;
        public static final int LAYOUT_IN_DISPLAY_CUTOUT_MODE_DEFAULT = 0;
        public static final int LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES = 1;
        public static final int LAYOUT_IN_DISPLAY_CUTOUT_MODE_NEVER = 2;
        public static final int LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS = 3;
        public static final float BRIGHTNESS_OVERRIDE_NONE = -1.0f;

        public int flags;
        public int gravity;
        public int x;
        public int y;
        public int softInputMode;
        public int layoutInDisplayCutoutMode;
        public int windowAnimations;
        public float screenBrightness = BRIGHTNESS_OVERRIDE_NONE;
        public float dimAmount = 1.0f;
        public float alpha = 1.0f;

        public LayoutParams() {
            super(MATCH_PARENT, MATCH_PARENT);
        }
    }
}
