/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.content.Intent;
import android.graphics.drawable.Drawable;
import android.util.AttributeSet;
import android.view.Gravity;
import android.view.View;
import dev.meari.android.Host;
import java.util.ArrayList;

/**
 * 탭으로 나눈 화면. 탭 단추의 줄(TabWidget, android:id/tabs)과 내용이 놓이는 곳
 * (android:id/tabcontent)을 품고, 고른 탭의 내용만 보인다.
 */
public class TabHost extends FrameLayout {
    public interface OnTabChangeListener {
        void onTabChanged(String tabId);
    }

    public interface TabContentFactory {
        View createTabContent(String tag);
    }

    /** 탭 하나: 이름표, 단추에 보일 것, 내용을 어디서 얻을지. */
    public class TabSpec {
        private final String tag;
        private CharSequence label;
        private View indicator;
        private int viewId;
        private TabContentFactory factory;
        private Intent intent;
        private View content;
        private TextView labelView;
        private View bar;

        private TabSpec(String tag) {
            this.tag = tag;
        }

        public TabSpec setIndicator(CharSequence label) {
            this.label = label;
            return this;
        }

        public TabSpec setIndicator(CharSequence label, Drawable icon) {
            this.label = label;
            return this;
        }

        public TabSpec setIndicator(View view) {
            indicator = view;
            return this;
        }

        public TabSpec setContent(int viewId) {
            this.viewId = viewId;
            return this;
        }

        public TabSpec setContent(TabContentFactory contentFactory) {
            factory = contentFactory;
            return this;
        }

        /** 내용이 다른 화면(Activity)인 탭: 그 화면을 만들어 그 내용을 탭 안에 넣는다. */
        public TabSpec setContent(Intent intent) {
            this.intent = intent;
            return this;
        }

        public String getTag() {
            return tag;
        }
    }

    private static final int ID_TABS = 0x01020013;
    private static final int ID_CONTENT = 0x01020011;
    private static final int ACCENT = 0xff00796b;

    private final ArrayList<TabSpec> specs = new ArrayList<TabSpec>();
    private TabWidget tabs;
    private FrameLayout tabContent;
    private int current = -1;
    private OnTabChangeListener listener;

    public TabHost(Context context) {
        super(context);
    }

    public TabHost(Context context, AttributeSet attrs) {
        super(context, attrs);
    }

    public TabHost(Context context, AttributeSet attrs, int defStyle) {
        super(context, attrs);
    }

    public TabSpec newTabSpec(String tag) {
        if (tag == null) {
            throw new IllegalArgumentException("tag must be non-null");
        }
        return new TabSpec(tag);
    }

    public void setup() {
        View found = findViewById(ID_TABS);
        if (!(found instanceof TabWidget)) {
            throw new RuntimeException(
                    "Your TabHost must have a TabWidget whose id attribute is "
                            + "'android.R.id.tabs'");
        }
        tabs = (TabWidget) found;
        found = findViewById(ID_CONTENT);
        if (!(found instanceof FrameLayout)) {
            throw new RuntimeException(
                    "Your TabHost must have a FrameLayout whose id attribute is "
                            + "'android.R.id.tabcontent'");
        }
        tabContent = (FrameLayout) found;
    }

    public void setup(android.app.LocalActivityManager activityGroup) {
        setup();
    }

    public void addTab(TabSpec spec) {
        if (tabs == null) {
            setup();
        }
        if (spec.viewId != 0) {
            spec.content = tabContent.findViewById(spec.viewId);
            if (spec.content == null) {
                throw new RuntimeException(
                        "Could not create tab content because could not find view with id "
                                + spec.viewId);
            }
            spec.content.setVisibility(GONE);
        } else if (spec.factory == null && spec.intent == null) {
            throw new IllegalArgumentException("you must specify a way to create the tab content");
        }
        final int index = specs.size();
        View button = spec.indicator;
        if (button == null) {
            // 단추: 글자와, 골랐을 때 보이는 밑줄.
            LinearLayout box = new LinearLayout(getContext());
            box.setOrientation(LinearLayout.VERTICAL);
            TextView text = new TextView(getContext());
            text.setText(spec.label == null ? "" : spec.label);
            text.setGravity(Gravity.CENTER);
            text.setPadding(8, 12, 8, 9);
            text.setSingleLine(true);
            box.addView(text, new LinearLayout.LayoutParams(-1, -2));
            View bar = new View(getContext());
            bar.setBackgroundColor(ACCENT);
            bar.setVisibility(INVISIBLE);
            box.addView(bar, new LinearLayout.LayoutParams(-1, 3));
            spec.labelView = text;
            spec.bar = bar;
            button = box;
        }
        button.setClickable(true);
        button.setOnClickListener(new OnClickListener() {
            public void onClick(View v) {
                setCurrentTab(index);
            }
        });
        tabs.addView(button, new LinearLayout.LayoutParams(0, -2, 1f));
        specs.add(spec);
        if (current < 0) {
            setCurrentTab(0);
        }
    }

    public void clearAllTabs() {
        if (tabs != null) {
            tabs.removeAllViews();
        }
        if (tabContent != null) {
            tabContent.removeAllViews();
        }
        specs.clear();
        current = -1;
    }

    public void setCurrentTab(int index) {
        if (index < 0 || index >= specs.size() || index == current) {
            return;
        }
        if (current >= 0 && specs.get(current).content != null) {
            specs.get(current).content.setVisibility(GONE);
        }
        current = index;
        TabSpec spec = specs.get(index);
        if (spec.content == null) {
            if (spec.factory != null) {
                spec.content = spec.factory.createTabContent(spec.tag);
            } else if (spec.intent != null) {
                spec.content = Host.embed(spec.intent);
            }
            if (spec.content != null && spec.content.getParent() == null) {
                tabContent.addView(spec.content, new FrameLayout.LayoutParams(-1, -1));
            }
        }
        if (spec.content != null) {
            spec.content.setVisibility(VISIBLE);
        }
        tabs.setCurrentTab(index);
        for (int i = 0; i < specs.size(); i++) {
            if (specs.get(i).bar != null) {
                specs.get(i).bar.setVisibility(i == index ? VISIBLE : INVISIBLE);
            }
        }
        if (listener != null) {
            listener.onTabChanged(spec.tag);
        }
    }

    public void setCurrentTabByTag(String tag) {
        for (int i = 0; i < specs.size(); i++) {
            if (specs.get(i).tag.equals(tag)) {
                setCurrentTab(i);
                return;
            }
        }
    }

    public int getCurrentTab() {
        return current;
    }

    public String getCurrentTabTag() {
        return current < 0 ? null : specs.get(current).tag;
    }

    public View getCurrentTabView() {
        return current < 0 ? null : tabs.getChildTabViewAt(current);
    }

    public View getCurrentView() {
        return current < 0 ? null : specs.get(current).content;
    }

    public TabWidget getTabWidget() {
        return tabs;
    }

    public FrameLayout getTabContentView() {
        return tabContent;
    }

    public void setOnTabChangedListener(OnTabChangeListener l) {
        listener = l;
    }
}
