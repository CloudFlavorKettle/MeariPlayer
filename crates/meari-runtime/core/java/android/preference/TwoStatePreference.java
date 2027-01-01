/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.preference;

import android.content.Context;
import android.util.AttributeSet;

/** 켜고 끄는 항목. 값은 참·거짓으로 저장된다. */
public abstract class TwoStatePreference extends Preference {
    private boolean checked;
    private boolean disableDependentsState;

    public TwoStatePreference(Context context, AttributeSet attrs) {
        super(context, attrs);
    }

    public boolean isChecked() {
        return checked;
    }

    public void setChecked(boolean checked) {
        boolean changed = this.checked != checked;
        this.checked = checked;
        persistBoolean(checked);
        if (changed) {
            notifyChanged();
        }
    }

    public void setDisableDependentsState(boolean disableDependentsState) {
        this.disableDependentsState = disableDependentsState;
    }

    @Override
    public boolean shouldDisableDependents() {
        return checked == disableDependentsState || super.shouldDisableDependents();
    }

    @Override
    protected void onClick() {
        boolean next = !checked;
        if (callChangeListener(Boolean.valueOf(next))) {
            setChecked(next);
        }
    }

    @Override
    protected void onSetInitialValue(boolean restorePersistedValue, Object defaultValue) {
        setChecked(restorePersistedValue
                ? getPersistedBoolean(checked)
                : "true".equals(String.valueOf(defaultValue)));
    }

    @Override
    String widgetText() {
        return checked ? "켜짐" : "꺼짐";
    }

    @Override
    boolean widgetOn() {
        return checked;
    }
}
