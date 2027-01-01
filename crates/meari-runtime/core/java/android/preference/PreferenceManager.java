/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.preference;

import android.content.Context;
import android.content.SharedPreferences;

public class PreferenceManager {
    private final Context context;

    private PreferenceManager(Context context) {
        this.context = context;
    }

    static PreferenceManager of(Context context) {
        return new PreferenceManager(context);
    }

    public SharedPreferences getSharedPreferences() {
        return getDefaultSharedPreferences(context);
    }

    public PreferenceScreen createPreferenceScreen(Context context) {
        return new PreferenceScreen(context, null);
    }

    /** 앱의 기본 설정 저장소. 이름은 "패키지_preferences"다. */
    public static SharedPreferences getDefaultSharedPreferences(Context context) {
        return context.getSharedPreferences(context.getPackageName() + "_preferences", 0);
    }
}
