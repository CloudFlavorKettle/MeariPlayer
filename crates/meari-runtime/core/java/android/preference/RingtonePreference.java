/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.preference;

import android.app.AlertDialog;
import android.content.Context;
import android.content.DialogInterface;
import android.media.RingtoneManager;
import android.util.AttributeSet;

/**
 * 벨소리를 고르는 항목. 메아리에는 폰의 벨소리들이 없어서 "소리 없음"과 메아리가 만든
 * 종소리 가운데 고른다. 고른 것은 폰에서처럼 주소(글자)로 저장된다: 소리 없음은 빈 글자.
 */
public class RingtonePreference extends Preference {
    public RingtonePreference(Context context, AttributeSet attrs) {
        super(context, attrs);
    }

    @Override
    protected void onClick() {
        final String bell = RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE).toString();
        String now = getPersistedString("");
        new AlertDialog.Builder(getContext())
                .setTitle(getTitle())
                .setSingleChoiceItems(new CharSequence[] {"소리 없음", "메아리 종소리"},
                        now == null || now.length() == 0 ? 0 : 1,
                        new DialogInterface.OnClickListener() {
                            @Override
                            public void onClick(DialogInterface dialog, int which) {
                                String picked = which == 0 ? "" : bell;
                                if (callChangeListener(picked)) {
                                    persistString(picked);
                                    // 고른 소리를 들려준다.
                                    RingtoneManager.getRingtone(getContext(),
                                            android.net.Uri.parse(picked)).play();
                                }
                                dialog.dismiss();
                            }
                        })
                .setNegativeButton("취소", null)
                .show();
    }
}
