/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.preference;

import android.app.AlertDialog;
import android.content.Context;
import android.content.DialogInterface;
import android.util.AttributeSet;
import android.widget.CheckBox;
import android.widget.LinearLayout;
import dev.meari.android.Host;
import java.util.HashSet;
import java.util.Set;

/** 여러 개를 고르는 설정 항목. 누르면 항목마다 네모 표시가 달린 대화 상자가 뜬다. */
public class MultiSelectListPreference extends DialogPreference {
    private CharSequence[] entries;
    private CharSequence[] entryValues;
    private Set<String> values = new HashSet<String>();

    public MultiSelectListPreference(Context context, AttributeSet attrs) {
        super(context, attrs);
        if (attrs != null) {
            entries = Host.attrArray(attrs, "entries");
            entryValues = Host.attrArray(attrs, "entryValues");
        }
    }

    public MultiSelectListPreference(Context context) {
        this(context, null);
    }

    public void setEntries(CharSequence[] entries) {
        this.entries = entries;
    }

    public void setEntries(int entriesResId) {
        setEntries(getContext().getResources().getTextArray(entriesResId));
    }

    public CharSequence[] getEntries() {
        return entries;
    }

    public void setEntryValues(CharSequence[] entryValues) {
        this.entryValues = entryValues;
    }

    public void setEntryValues(int entryValuesResId) {
        setEntryValues(getContext().getResources().getTextArray(entryValuesResId));
    }

    public CharSequence[] getEntryValues() {
        return entryValues;
    }

    public void setValues(Set<String> values) {
        this.values = new HashSet<String>(values);
        if (shouldPersist()) {
            getEditor().putStringSet(getKey(), this.values).apply();
        }
        notifyChanged();
    }

    public Set<String> getValues() {
        return values;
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

    @Override
    @SuppressWarnings("unchecked")
    protected void onSetInitialValue(boolean restorePersistedValue, Object defaultValue) {
        Set<String> initial = defaultValue instanceof Set ? (Set<String>) defaultValue : values;
        if (restorePersistedValue && shouldPersist()) {
            initial = getSharedPreferences().getStringSet(getKey(), initial);
        }
        setValues(initial);
    }

    @Override
    protected void onClick() {
        if (entries == null || entryValues == null) {
            return;
        }
        LinearLayout list = new LinearLayout(getContext());
        list.setOrientation(LinearLayout.VERTICAL);
        final CheckBox[] boxes = new CheckBox[entries.length];
        for (int i = 0; i < entries.length; i++) {
            boxes[i] = new CheckBox(getContext());
            boxes[i].setText(entries[i]);
            boxes[i].setChecked(i < entryValues.length && values.contains(entryValues[i].toString()));
            list.addView(boxes[i]);
        }
        new AlertDialog.Builder(getContext())
                .setTitle(getDialogTitle())
                .setView(list)
                .setPositiveButton("확인", new DialogInterface.OnClickListener() {
                    @Override
                    public void onClick(DialogInterface dialog, int which) {
                        HashSet<String> picked = new HashSet<String>();
                        for (int i = 0; i < boxes.length && i < entryValues.length; i++) {
                            if (boxes[i].isChecked()) {
                                picked.add(entryValues[i].toString());
                            }
                        }
                        if (callChangeListener(picked)) {
                            setValues(picked);
                        }
                    }
                })
                .setNegativeButton("취소", null)
                .show();
    }
}
