/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.preference;

import android.content.Context;
import android.util.AttributeSet;

/** 설정 화면 전체를 담는 묶음. */
public final class PreferenceScreen extends PreferenceGroup {
    public PreferenceScreen(Context context, AttributeSet attrs) {
        super(context, attrs);
    }
}
