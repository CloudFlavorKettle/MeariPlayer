/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.preference;

import android.app.AlertDialog;
import android.content.Context;
import android.content.DialogInterface;
import android.util.AttributeSet;
import dev.meari.android.Host;

/** 여럿 가운데 하나를 고르는 항목. 보이는 이름(entries)과 저장되는 값(entryValues)이 짝이다. */
public class ListPreference extends DialogPreference {
    private CharSequence[] entries;
    private CharSequence[] entryValues;
    private String value;

    public ListPreference(Context context, AttributeSet attrs) {
        super(context, attrs);
        if (attrs != null) {
            entries = Host.attrArray(attrs, "entries");
            entryValues = Host.attrArray(attrs, "entryValues");
        }
    }

    public ListPreference(Context context) {
        this(context, null);
    }

    public void setEntries(CharSequence[] entries) {
        this.entries = entries;
    }

    public CharSequence[] getEntries() {
        return entries;
    }

    public void setEntryValues(CharSequence[] entryValues) {
        this.entryValues = entryValues;
    }

    public CharSequence[] getEntryValues() {
        return entryValues;
    }

    public void setValue(String value) {
        boolean changed = value == null ? this.value != null : !value.equals(this.value);
        this.value = value;
        persistString(value);
        if (changed) {
            notifyChanged();
        }
    }

    public String getValue() {
        return value;
    }

    public void setValueIndex(int index) {
        if (entryValues != null) {
            setValue(entryValues[index].toString());
        }
    }

    public int findIndexOfValue(String value) {
        if (value != null && entryValues != null) {
            for (int i = entryValues.length - 1; i >= 0; i--) {
                if (entryValues[i].toString().equals(value)) {
                    return i;
                }
            }
        }
        return -1;
    }

    /** 고른 값의 보이는 이름. */
    public CharSequence getEntry() {
        int index = findIndexOfValue(value);
        return index >= 0 && entries != null && index < entries.length ? entries[index] : null;
    }

    @Override
    protected void onSetInitialValue(boolean restorePersistedValue, Object defaultValue) {
        setValue(restorePersistedValue
                ? getPersistedString(value)
                : String.valueOf(defaultValue));
    }

    @Override
    protected void onClick() {
        if (entries == null || entryValues == null) {
            return;
        }
        new AlertDialog.Builder(getContext())
                .setTitle(getDialogTitle())
                .setSingleChoiceItems(entries, findIndexOfValue(value),
                        new DialogInterface.OnClickListener() {
                            @Override
                            public void onClick(DialogInterface dialog, int which) {
                                String picked = entryValues[which].toString();
                                if (callChangeListener(picked)) {
                                    setValue(picked);
                                }
                                dialog.dismiss();
                            }
                        })
                .setNegativeButton("취소", null)
                .show();
    }

    @Override
    String widgetText() {
        CharSequence entry = getEntry();
        return entry == null ? null : entry.toString();
    }
}
