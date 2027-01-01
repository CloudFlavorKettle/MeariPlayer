/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.preference;

import android.app.Activity;
import android.os.Bundle;
import android.view.View;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import dev.meari.android.Host;

/**
 * 설정 화면. 항목들(res/xml)을 읽어 한 줄씩 보여 주고, 누르면 값을 바꿔 앱의 기본 설정
 * 저장소에 적는다.
 */
public class PreferenceActivity extends Activity {
    private PreferenceScreen screen;
    private LinearLayout list;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
    }

    public PreferenceManager getPreferenceManager() {
        return PreferenceManager.of(this);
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

    /** 설정 화면 XML의 항목들을 이 화면에 더한다. */
    public void addPreferencesFromResource(int preferencesResId) {
        PreferenceScreen target = screen != null ? screen : new PreferenceScreen(this, null);
        // 항목을 하나 넣을 때마다 다시 그리지 않도록, 다 넣은 뒤에 화면에 건다.
        target.onChanged = null;
        Host.inflatePreferences(this, preferencesResId, target);
        setPreferenceScreen(target);
    }

    public Preference findPreference(CharSequence key) {
        return screen == null ? null : screen.findPreference(key);
    }

    /** 항목들의 줄을 다시 만든다. */
    private void rebuild() {
        if (list == null) {
            list = new LinearLayout(this);
            list.setOrientation(LinearLayout.VERTICAL);
            ScrollView scroll = new ScrollView(this);
            scroll.addView(list);
            setContentView(scroll);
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
                    TextView header = new TextView(this);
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
            View line = new View(this);
            line.setBackgroundColor(Host.dividerColor());
            Host.layout(line, -1, 1, 0f, 0);
            list.addView(line);
        }
    }
}
