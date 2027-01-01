/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.preference;

import android.content.Context;
import android.util.AttributeSet;
import dev.meari.android.Host;

/** 누르면 대화 상자가 떠서 값을 정하는 항목. */
public abstract class DialogPreference extends Preference {
    private CharSequence dialogTitle;

    public DialogPreference(Context context, AttributeSet attrs) {
        super(context, attrs);
        if (attrs != null) {
            dialogTitle = Host.attr(attrs, "dialogTitle");
        }
    }

    /** 대화 상자의 제목. 따로 정하지 않았으면 항목의 제목이다. */
    public CharSequence getDialogTitle() {
        return dialogTitle != null ? dialogTitle : getTitle();
    }

    public void setDialogTitle(CharSequence dialogTitle) {
        this.dialogTitle = dialogTitle;
    }
}
