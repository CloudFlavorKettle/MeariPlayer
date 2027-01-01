/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.media;

import android.content.Context;
import android.net.Uri;

/** 벨소리 찾기. 메아리에는 아직 소리가 없어서, 울리지 않는 벨소리를 내준다. */
public class RingtoneManager {
    public static final int TYPE_RINGTONE = 1;
    public static final int TYPE_NOTIFICATION = 2;
    public static final int TYPE_ALARM = 4;
    public static final int TYPE_ALL = 7;

    private RingtoneManager() {
    }

    public static Ringtone getRingtone(Context context, Uri ringtoneUri) {
        return new Ringtone();
    }

    public static Uri getDefaultUri(int type) {
        return Uri.parse("content://settings/system/ringtone");
    }
}
