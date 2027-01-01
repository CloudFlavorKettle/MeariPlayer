/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.preference;

import android.content.Context;
import android.util.AttributeSet;
import android.widget.Toast;
import dev.meari.android.Host;

/** 벨소리를 고르는 항목. 메아리에는 아직 소리가 없어서 고를 수 없다. */
public class RingtonePreference extends Preference {
    public RingtonePreference(Context context, AttributeSet attrs) {
        super(context, attrs);
    }

    @Override
    protected void onClick() {
        Host.notice("RingtonePreference (소리는 아직 없음)");
        Toast.makeText(getContext(), "메아리에는 아직 소리가 없습니다", Toast.LENGTH_SHORT).show();
    }
}
