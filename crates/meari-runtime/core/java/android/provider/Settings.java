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

    public static final class System {
        private System() {
        }

        public static final Uri DEFAULT_RINGTONE_URI =
                Uri.parse("content://settings/system/ringtone");
        public static final Uri DEFAULT_NOTIFICATION_URI =
                Uri.parse("content://settings/system/notification_sound");
        public static final Uri DEFAULT_ALARM_ALERT_URI =
                Uri.parse("content://settings/system/alarm_alert");
    }
}
