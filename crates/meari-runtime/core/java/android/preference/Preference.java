/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.preference;

import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.util.AttributeSet;
import android.view.Gravity;
import android.view.View;
import android.widget.LinearLayout;
import android.widget.TextView;
import dev.meari.android.Host;

/**
 * 설정 화면의 항목 하나. 값은 앱의 기본 설정 저장소에 key로 적힌다.
 * 화면 XML(res/xml)의 요소 하나가 항목 하나다.
 */
public class Preference implements Comparable<Preference> {
    public interface OnPreferenceClickListener {
        boolean onPreferenceClick(Preference preference);
    }

    public interface OnPreferenceChangeListener {
        boolean onPreferenceChange(Preference preference, Object newValue);
    }

    private final Context context;
    private String key;
    private CharSequence title;
    private CharSequence summary;
    private Object defaultValue;
    private String dependency;
    private boolean enabled = true;
    private boolean selectable = true;
    private boolean persistent = true;
    private boolean initialized;
    private Intent intent;
    private OnPreferenceClickListener onClick;
    private OnPreferenceChangeListener onChange;
    PreferenceGroup parent;

    public Preference(Context context, AttributeSet attrs, int defStyleAttr) {
        this(context, attrs);
    }

    public Preference(Context context, AttributeSet attrs) {
        this.context = context;
        if (attrs != null) {
            key = Host.attr(attrs, "key");
            title = Host.attr(attrs, "title");
            summary = Host.attr(attrs, "summary");
            defaultValue = Host.attr(attrs, "defaultValue");
            dependency = Host.attr(attrs, "dependency");
            enabled = !"false".equals(Host.attr(attrs, "enabled"));
            selectable = !"false".equals(Host.attr(attrs, "selectable"));
            persistent = !"false".equals(Host.attr(attrs, "persistent"));
        }
    }

    public Preference(Context context) {
        this(context, null);
    }

    public Context getContext() {
        return context;
    }

    public String getKey() {
        return key;
    }

    public void setKey(String key) {
        this.key = key;
    }

    public boolean hasKey() {
        return key != null && key.length() > 0;
    }

    public CharSequence getTitle() {
        return title;
    }

    public void setTitle(CharSequence title) {
        this.title = title;
        notifyChanged();
    }

    public void setTitle(int titleResId) {
        setTitle(context.getString(titleResId));
    }

    public CharSequence getSummary() {
        return summary;
    }

    public void setSummary(CharSequence summary) {
        this.summary = summary;
        notifyChanged();
    }

    public void setSummary(int summaryResId) {
        setSummary(context.getString(summaryResId));
    }

    public void setEnabled(boolean enabled) {
        this.enabled = enabled;
        notifyChanged();
    }

    /** 켜져 있고, 기대는 항목(dependency)도 켜져 있는가. */
    public boolean isEnabled() {
        if (!enabled) {
            return false;
        }
        if (dependency != null) {
            Preference other = root().findPreference(dependency);
            if (other != null && other != this && other.shouldDisableDependents()) {
                return false;
            }
        }
        return true;
    }

    public void setSelectable(boolean selectable) {
        this.selectable = selectable;
    }

    public boolean isSelectable() {
        return selectable;
    }

    public void setPersistent(boolean persistent) {
        this.persistent = persistent;
    }

    public boolean isPersistent() {
        return persistent;
    }

    public void setDependency(String dependencyKey) {
        dependency = dependencyKey;
        notifyChanged();
    }

    public String getDependency() {
        return dependency;
    }

    public void setDefaultValue(Object defaultValue) {
        this.defaultValue = defaultValue;
    }

    public void setIntent(Intent intent) {
        this.intent = intent;
    }

    public Intent getIntent() {
        return intent;
    }

    public void setOnPreferenceClickListener(OnPreferenceClickListener listener) {
        onClick = listener;
    }

    public OnPreferenceClickListener getOnPreferenceClickListener() {
        return onClick;
    }

    public void setOnPreferenceChangeListener(OnPreferenceChangeListener listener) {
        onChange = listener;
    }

    public OnPreferenceChangeListener getOnPreferenceChangeListener() {
        return onChange;
    }

    /** 이 항목에 기대는 항목들을 꺼야 하는가. */
    public boolean shouldDisableDependents() {
        return !isEnabled();
    }

    public SharedPreferences getSharedPreferences() {
        return PreferenceManager.getDefaultSharedPreferences(context);
    }

    public SharedPreferences.Editor getEditor() {
        return getSharedPreferences().edit();
    }

    protected boolean shouldPersist() {
        return persistent && hasKey();
    }

    protected boolean persistString(String value) {
        if (shouldPersist()) {
            getEditor().putString(key, value).commit();
        }
        return shouldPersist();
    }

    protected String getPersistedString(String defaultReturnValue) {
        return shouldPersist()
                ? getSharedPreferences().getString(key, defaultReturnValue)
                : defaultReturnValue;
    }

    protected boolean persistBoolean(boolean value) {
        if (shouldPersist()) {
            getEditor().putBoolean(key, value).commit();
        }
        return shouldPersist();
    }

    protected boolean getPersistedBoolean(boolean defaultReturnValue) {
        return shouldPersist()
                ? getSharedPreferences().getBoolean(key, defaultReturnValue)
                : defaultReturnValue;
    }

    protected boolean persistInt(int value) {
        if (shouldPersist()) {
            getEditor().putInt(key, value).commit();
        }
        return shouldPersist();
    }

    protected int getPersistedInt(int defaultReturnValue) {
        return shouldPersist()
                ? getSharedPreferences().getInt(key, defaultReturnValue)
                : defaultReturnValue;
    }

    /** 앱이 값의 변경을 받아들이는지 묻는다. 듣는 쪽이 없으면 받아들인 것이다. */
    protected boolean callChangeListener(Object newValue) {
        return onChange == null || onChange.onPreferenceChange(this, newValue);
    }

    /** 처음 값을 정한다: 저장된 값이 있으면 그것(restore), 없으면 XML의 기본값. */
    protected void onSetInitialValue(boolean restorePersistedValue, Object defaultValue) {
    }

    /** 폰에서는 목록의 줄을 채울 때 불린다. 메아리는 줄을 직접 만들어서 부르지 않는다. */
    protected void onBindView(View view) {
    }

    protected void onClick() {
    }

    /** 설정 화면에 붙을 때 한 번, 처음 값을 정한다. */
    void attach() {
        if (initialized) {
            return;
        }
        initialized = true;
        if (shouldPersist() && getSharedPreferences().contains(key)) {
            onSetInitialValue(true, null);
        } else if (defaultValue != null) {
            onSetInitialValue(false, defaultValue);
        }
    }

    /** 이 항목이 든 설정 화면의 뿌리. */
    PreferenceGroup root() {
        PreferenceGroup group = this instanceof PreferenceGroup ? (PreferenceGroup) this : parent;
        while (group != null && group.parent != null) {
            group = group.parent;
        }
        return group != null ? group : new PreferenceScreen(context, null);
    }

    /** 보이는 것이 바뀌었다: 설정 화면이 다시 그려지게 한다. */
    protected void notifyChanged() {
        PreferenceGroup top = root();
        if (top.onChanged != null) {
            top.onChanged.run();
        }
    }

    /** 줄의 오른쪽에 보일 글자 (켜짐·꺼짐 등). 없으면 null. */
    String widgetText() {
        return null;
    }

    /** 줄의 오른쪽 글자를 강조하는가. */
    boolean widgetOn() {
        return false;
    }

    /** 눌렸다. */
    void performClick() {
        if (!isEnabled() || !selectable) {
            return;
        }
        onClick();
        if (onClick != null && onClick.onPreferenceClick(this)) {
            return;
        }
        if (intent != null) {
            context.startActivity(intent);
        }
    }

    /** 설정 화면에 보일 이 항목의 줄. */
    View makeRow() {
        boolean on = isEnabled();
        LinearLayout row = new LinearLayout(context);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(16, 10, 16, 10);
        LinearLayout texts = new LinearLayout(context);
        texts.setOrientation(LinearLayout.VERTICAL);
        Host.layout(texts, 0, -2, 1f, 0);
        TextView name = new TextView(context);
        name.setText(title == null ? "" : title);
        name.setTextSize(18);
        if (!on) {
            name.setTextColor(Host.dimTextColor());
        }
        texts.addView(name);
        if (summary != null && summary.length() > 0) {
            TextView detail = new TextView(context);
            detail.setText(summary);
            detail.setTextSize(14);
            detail.setTextColor(Host.dimTextColor());
            texts.addView(detail);
        }
        row.addView(texts);
        String widget = widgetText();
        if (widget != null) {
            TextView state = new TextView(context);
            state.setText(widget);
            state.setTextSize(16);
            state.setTextColor(on && widgetOn() ? Host.accentColor() : Host.dimTextColor());
            row.addView(state);
        }
        if (on && selectable) {
            row.setOnClickListener(new View.OnClickListener() {
                @Override
                public void onClick(View v) {
                    performClick();
                }
            });
        }
        return row;
    }

    @Override
    public int compareTo(Preference another) {
        return 0;
    }

    @Override
    public String toString() {
        return (title == null ? "" : title) + " " + (summary == null ? "" : summary);
    }
}
