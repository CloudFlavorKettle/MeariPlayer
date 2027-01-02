/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import dev.meari.android.Host;

/**
 * 화면 위쪽의 제목 띠. 메아리의 앱 창에는 평소에 이 띠가 보이지 않는다: 앱이 띠를 뷰
 * (android.widget.Toolbar)로 찾을 때에만 보인다. `Activity.getActionBar()`는 앱이 띠에 하는
 * 말 가운데 제목과 넣은 뷰를 기억하고, 나머지(단추, 탭 등)는 받기만 한다.
 */
public abstract class ActionBar {
    /** 화면마다 하나씩. 화면이 사라지면 함께 사라진다. */
    private static final java.util.WeakHashMap<Activity, ActionBar> BARS =
            new java.util.WeakHashMap<Activity, ActionBar>();

    private Activity activity;
    /** 화면에 보이는 띠. 앱이 띠를 뷰로 찾았을 때만 있다. */
    private android.widget.Toolbar toolbar;
    private CharSequence title;
    private CharSequence subtitle;
    private android.view.View custom;

    /**
     * 런타임이 부른다: 이 화면의 띠. 띠는 평소에 보이지 않고, 앱이 하는 말(제목, 넣은 뷰)을
     * 기억해 두었다가 띠가 보이게 되면 거기에 보인다.
     */
    static ActionBar of(Activity activity) {
        synchronized (BARS) {
            ActionBar bar = BARS.get(activity);
            if (bar == null) {
                bar = new ActionBar() {
                };
                bar.activity = activity;
                BARS.put(activity, bar);
            }
            return bar;
        }
    }

    /** 보이는 띠(Toolbar)가 생겼다: 기억해 둔 것을 옮긴다. */
    public static void attach(Activity activity, android.widget.Toolbar toolbar) {
        ActionBar bar = of(activity);
        bar.toolbar = toolbar;
        if (bar.title != null) {
            toolbar.setTitle(bar.title);
        }
        if (bar.subtitle != null) {
            toolbar.setSubtitle(bar.subtitle);
        }
        if (bar.custom != null) {
            toolbar.setCustomView(bar.custom);
        }
    }

    public void hide() {
        if (toolbar != null) {
            toolbar.setVisibility(android.view.View.GONE);
        }
    }

    public void show() {
        if (toolbar != null) {
            toolbar.setVisibility(android.view.View.VISIBLE);
        }
    }

    public boolean isShowing() {
        return toolbar != null && toolbar.getVisibility() == android.view.View.VISIBLE;
    }

    public void setTitle(CharSequence title) {
        this.title = title;
        if (toolbar != null) {
            toolbar.setTitle(title);
        }
    }

    public void setSubtitle(CharSequence subtitle) {
        this.subtitle = subtitle;
        if (toolbar != null) {
            toolbar.setSubtitle(subtitle);
        }
    }

    public void setDisplayHomeAsUpEnabled(boolean showHomeAsUp) {
    }

    public void setDisplayShowTitleEnabled(boolean showTitle) {
    }

    public void setTitle(int resId) {
        setTitle(activity == null ? null : activity.getText(resId));
    }

    public void setSubtitle(int resId) {
        setSubtitle(activity == null ? null : activity.getText(resId));
    }

    public CharSequence getTitle() {
        return title;
    }

    public CharSequence getSubtitle() {
        return subtitle;
    }

    public void setCustomView(android.view.View view) {
        custom = view;
        if (toolbar != null) {
            toolbar.setCustomView(view);
        }
    }

    public void setCustomView(int resId) {
        setCustomView(android.view.LayoutInflater.from(activity).inflate(resId, null));
    }

    public android.view.View getCustomView() {
        return custom;
    }

    public void setIcon(int resId) {
    }

    public void setIcon(android.graphics.drawable.Drawable icon) {
    }

    public void setLogo(int resId) {
    }

    public void setLogo(android.graphics.drawable.Drawable logo) {
    }

    public void setDisplayOptions(int options) {
    }

    public void setDisplayOptions(int options, int mask) {
    }

    public int getDisplayOptions() {
        return 0;
    }

    public void setDisplayUseLogoEnabled(boolean useLogo) {
    }

    public void setDisplayShowHomeEnabled(boolean showHome) {
    }

    public void setDisplayShowCustomEnabled(boolean showCustom) {
    }

    public void setHomeButtonEnabled(boolean enabled) {
    }

    public void setHomeActionContentDescription(int resId) {
    }

    public void setHomeActionContentDescription(CharSequence description) {
    }

    public void setHomeAsUpIndicator(int resId) {
    }

    public void setHomeAsUpIndicator(android.graphics.drawable.Drawable indicator) {
    }

    public void setBackgroundDrawable(android.graphics.drawable.Drawable drawable) {
    }

    public void setElevation(float elevation) {
    }

    public void setNavigationMode(int mode) {
    }

    public int getNavigationMode() {
        return 0;
    }

    public int getHeight() {
        return 0;
    }

    public android.content.Context getThemedContext() {
        return activity;
    }
}
