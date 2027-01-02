/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.preference;

import android.app.Fragment;
import android.os.Bundle;
import android.view.LayoutInflater;
import android.view.View;
import android.view.ViewGroup;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import dev.meari.android.Host;

/** 설정 항목들을 보여 주는 화면 조각. 설정 화면(PreferenceActivity)과 같은 줄들을 만든다. */
public abstract class PreferenceFragment extends Fragment {
    private PreferenceScreen screen;
    private LinearLayout list;

    public interface OnPreferenceStartFragmentCallback {
        boolean onPreferenceStartFragment(PreferenceFragment caller, Preference pref);
    }

    public PreferenceManager getPreferenceManager() {
        return PreferenceManager.of(getActivity());
    }

    public PreferenceScreen getPreferenceScreen() {
        return screen;
    }

    public void setPreferenceScreen(PreferenceScreen preferenceScreen) {
        screen = preferenceScreen;
        if (screen != null) {
            screen.onChanged = new Runnable() {
                @Override
                public void run() {
                    rebuild();
                }
            };
        }
        rebuild();
    }

    public void addPreferencesFromResource(int preferencesResId) {
        PreferenceScreen target =
                screen != null ? screen : new PreferenceScreen(getActivity(), null);
        target.onChanged = null;
        Host.inflatePreferences(getActivity(), preferencesResId, target);
        setPreferenceScreen(target);
    }

    public Preference findPreference(CharSequence key) {
        return screen == null ? null : screen.findPreference(key);
    }

    public boolean onPreferenceTreeClick(PreferenceScreen preferenceScreen, Preference preference) {
        return false;
    }

    @Override
    public View onCreateView(LayoutInflater inflater, ViewGroup container,
            Bundle savedInstanceState) {
        list = new LinearLayout(getActivity());
        list.setOrientation(LinearLayout.VERTICAL);
        ScrollView scroll = new ScrollView(getActivity());
        scroll.addView(list);
        rebuild();
        return scroll;
    }

    @Override
    public void onDestroyView() {
        super.onDestroyView();
        list = null;
    }

    private void rebuild() {
        if (list == null) {
            return;
        }
        list.removeAllViews();
        if (screen != null) {
            addRows(screen);
        }
    }

    private void addRows(PreferenceGroup group) {
        for (int i = 0; i < group.getPreferenceCount(); i++) {
            Preference item = group.getPreference(i);
            if (item instanceof PreferenceGroup) {
                CharSequence title = item.getTitle();
                if (title != null && title.length() > 0) {
                    TextView header = new TextView(getActivity());
                    header.setText(title);
                    header.setTextSize(14);
                    header.setTextColor(Host.accentColor());
                    header.setPadding(16, 18, 16, 4);
                    list.addView(header);
                }
                addRows((PreferenceGroup) item);
            } else {
                list.addView(item.makeRow());
            }
            View line = new View(getActivity());
            line.setBackgroundColor(Host.dividerColor());
            Host.layout(line, -1, 1, 0f, 0);
            list.addView(line);
        }
    }
}
