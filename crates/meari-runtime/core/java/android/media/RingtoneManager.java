/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.media;

import android.content.Context;
import android.net.Uri;

/** 벨소리 찾기. 메아리에는 종소리 하나뿐이다 ({@link Ringtone}). */
public class RingtoneManager {
    public static final int TYPE_RINGTONE = 1;
    public static final int TYPE_NOTIFICATION = 2;
    public static final int TYPE_ALARM = 4;
    public static final int TYPE_ALL = 7;
    public static final String EXTRA_RINGTONE_PICKED_URI =
            "android.intent.extra.ringtone.PICKED_URI";

    private RingtoneManager() {
    }

    /** 주소가 없거나 비어 있으면 소리 없는 벨소리. */
    public static Ringtone getRingtone(Context context, Uri ringtoneUri) {
        return new Ringtone(ringtoneUri == null || ringtoneUri.toString().length() == 0);
    }

    public static Uri getDefaultUri(int type) {
        return Uri.parse(Ringtone.BELL);
    }

    public static Uri getActualDefaultRingtoneUri(Context context, int type) {
        return Uri.parse(Ringtone.BELL);
    }
}
