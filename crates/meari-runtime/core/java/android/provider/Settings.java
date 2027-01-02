/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.provider;

import android.net.Uri;

/** 기기 설정. 메아리에는 기기 설정이 없어서 폰에서 쓰는 이름(주소)만 있다. */
public final class Settings {
    private Settings() {
    }

    public static final String ACTION_SETTINGS = "android.settings.SETTINGS";
    public static final String ACTION_APPLICATION_DETAILS_SETTINGS =
            "android.settings.APPLICATION_DETAILS_SETTINGS";
    public static final String ACTION_MANAGE_OVERLAY_PERMISSION =
            "android.settings.action.MANAGE_OVERLAY_PERMISSION";
    public static final String ACTION_DISPLAY_SETTINGS = "android.settings.DISPLAY_SETTINGS";
    public static final String ACTION_SOUND_SETTINGS = "android.settings.SOUND_SETTINGS";
    public static final String ACTION_DATE_SETTINGS = "android.settings.DATE_SETTINGS";

    /** 다른 앱 위에 그리기: 메아리의 앱 창은 자기 창에만 그린다. */
    public static boolean canDrawOverlays(android.content.Context context) {
        return false;
    }

    public static class SettingNotFoundException extends android.util.AndroidException {
        public SettingNotFoundException(String message) {
            super(message);
        }
    }

    /**
     * 기기 설정 값 묻기. 메아리에는 기기 설정이 없다: 어느 이름을 물어도 "없다"이고 (기본값을
     * 준 쪽은 기본값, 아니면 SettingNotFoundException 또는 null), 쓰는 것은 받지 않는다.
     */
    private static class Values {
        public static String getString(android.content.ContentResolver resolver, String name) {
            return null;
        }

        public static int getInt(android.content.ContentResolver resolver, String name, int def) {
            return def;
        }

        public static int getInt(android.content.ContentResolver resolver, String name)
                throws SettingNotFoundException {
            throw new SettingNotFoundException(name);
        }

        public static long getLong(android.content.ContentResolver resolver, String name,
                long def) {
            return def;
        }

        public static long getLong(android.content.ContentResolver resolver, String name)
                throws SettingNotFoundException {
            throw new SettingNotFoundException(name);
        }

        public static float getFloat(android.content.ContentResolver resolver, String name,
                float def) {
            return def;
        }

        public static float getFloat(android.content.ContentResolver resolver, String name)
                throws SettingNotFoundException {
            throw new SettingNotFoundException(name);
        }

        public static boolean putString(android.content.ContentResolver resolver, String name,
                String value) {
            return false;
        }

        public static boolean putInt(android.content.ContentResolver resolver, String name,
                int value) {
            return false;
        }

        public static boolean putLong(android.content.ContentResolver resolver, String name,
                long value) {
            return false;
        }

        public static boolean putFloat(android.content.ContentResolver resolver, String name,
                float value) {
            return false;
        }

        public static Uri getUriFor(String name) {
            return Uri.parse("content://settings/" + name);
        }
    }

    public static final class Secure extends Values {
        private Secure() {
        }

        public static final String ANDROID_ID = "android_id";
        public static final String DEFAULT_INPUT_METHOD = "default_input_method";
        public static final String ACCESSIBILITY_ENABLED = "accessibility_enabled";
    }

    public static final class Global extends Values {
        private Global() {
        }

        public static final String ANIMATOR_DURATION_SCALE = "animator_duration_scale";
        public static final String TRANSITION_ANIMATION_SCALE = "transition_animation_scale";
        public static final String WINDOW_ANIMATION_SCALE = "window_animation_scale";
        public static final String AIRPLANE_MODE_ON = "airplane_mode_on";
        public static final String AUTO_TIME = "auto_time";
        public static final String DEVICE_NAME = "device_name";
    }

    public static final class System extends Values {
        private System() {
        }

        public static final String SCREEN_BRIGHTNESS = "screen_brightness";
        public static final String SCREEN_BRIGHTNESS_MODE = "screen_brightness_mode";
        public static final String SCREEN_OFF_TIMEOUT = "screen_off_timeout";
        public static final String ACCELEROMETER_ROTATION = "accelerometer_rotation";
        public static final String FONT_SCALE = "font_scale";
        public static final String TIME_12_24 = "time_12_24";
        public static final String SOUND_EFFECTS_ENABLED = "sound_effects_enabled";
        public static final String HAPTIC_FEEDBACK_ENABLED = "haptic_feedback_enabled";

        public static final Uri DEFAULT_RINGTONE_URI =
                Uri.parse("content://settings/system/ringtone");
        public static final Uri DEFAULT_NOTIFICATION_URI =
                Uri.parse("content://settings/system/notification_sound");
        public static final Uri DEFAULT_ALARM_ALERT_URI =
                Uri.parse("content://settings/system/alarm_alert");
    }
}
