/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.preference;

import android.content.Context;
import android.util.AttributeSet;
import java.util.ArrayList;

/** 설정 항목들의 묶음. */
public abstract class PreferenceGroup extends Preference {
    private final ArrayList<Preference> items = new ArrayList<Preference>();
    /** 뿌리 묶음에만 있다: 보이는 것이 바뀌면 부를 일. */
    Runnable onChanged;

    public PreferenceGroup(Context context, AttributeSet attrs, int defStyleAttr) {
        super(context, attrs);
    }

    public PreferenceGroup(Context context, AttributeSet attrs) {
        super(context, attrs);
    }

    public boolean addPreference(Preference preference) {
        if (preference == null || items.contains(preference)) {
            return true;
        }
        items.add(preference);
        preference.parent = this;
        preference.attach();
        notifyChanged();
        return true;
    }

    public void addItemFromInflater(Preference preference) {
        addPreference(preference);
    }

    public boolean removePreference(Preference preference) {
        boolean removed = items.remove(preference);
        if (removed) {
            preference.parent = null;
            notifyChanged();
        }
        return removed;
    }

    public void removeAll() {
        for (Preference item : items) {
            item.parent = null;
        }
        items.clear();
        notifyChanged();
    }

    public int getPreferenceCount() {
        return items.size();
    }

    public Preference getPreference(int index) {
        return items.get(index);
    }

    /** 이 묶음과 그 아래에서 key가 같은 첫 항목. */
    public Preference findPreference(CharSequence key) {
        if (key == null) {
            return null;
        }
        String wanted = key.toString();
        if (wanted.equals(getKey())) {
            return this;
        }
        for (Preference item : items) {
            if (wanted.equals(item.getKey())) {
                return item;
            }
            if (item instanceof PreferenceGroup) {
                Preference found = ((PreferenceGroup) item).findPreference(key);
                if (found != null) {
                    return found;
                }
            }
        }
        return null;
    }
}
