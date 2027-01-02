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

    /**
     * 설정 화면 XML에 적힌 기본값들을 저장소에 적어 둔다 (이미 값이 있는 항목은 두고).
     * 폰에서는 한 번 하고 나면 다시 하지 않지만(readAgain이 false일 때) 메아리는 부를 때마다
     * 한다: 있는 값은 건드리지 않으므로 결과는 같다.
     */
    public static void setDefaultValues(Context context, int resId, boolean readAgain) {
        dev.meari.android.Host.inflatePreferences(context, resId,
                new PreferenceScreen(context, null));
    }

    public static void setDefaultValues(Context context, String sharedPreferencesName,
            int sharedPreferencesMode, int resId, boolean readAgain) {
        setDefaultValues(context, resId, readAgain);
    }

    /** 앱의 기본 설정 저장소. 이름은 "패키지_preferences"다. */
    public static SharedPreferences getDefaultSharedPreferences(Context context) {
        return context.getSharedPreferences(context.getPackageName() + "_preferences", 0);
    }
}
