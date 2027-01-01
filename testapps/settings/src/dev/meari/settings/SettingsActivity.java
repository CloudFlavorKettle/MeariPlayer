package dev.meari.settings;

import android.app.Dialog;
import android.os.Bundle;
import android.preference.Preference;
import android.preference.PreferenceActivity;
import android.widget.TextView;

/** 설정 화면. 항목들은 res/xml/settings.xml에 적혀 있다. */
public class SettingsActivity extends PreferenceActivity {
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        addPreferencesFromResource(R.xml.settings);
        findPreference("about").setOnPreferenceClickListener(
                new Preference.OnPreferenceClickListener() {
                    @Override
                    public boolean onPreferenceClick(Preference preference) {
                        showAbout();
                        return true;
                    }
                });
    }

    /** 화면 XML로 내용을 채운 대화 상자. 글이 길어서 밀어 가며 본다. */
    private void showAbout() {
        Dialog dialog = new Dialog(this);
        dialog.setTitle("메아리 설정 1.0");
        dialog.setContentView(R.layout.about);
        StringBuilder text = new StringBuilder();
        for (int i = 1; i <= 30; i++) {
            text.append(i).append("번째 줄");
            if (i < 30) {
                text.append('\n');
            }
        }
        ((TextView) dialog.findViewById(R.id.about_text)).setText(text);
        dialog.show();
    }
}
