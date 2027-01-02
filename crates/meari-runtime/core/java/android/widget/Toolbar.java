/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.app.Activity;
import android.content.Context;
import android.graphics.drawable.Drawable;
import android.util.AttributeSet;
import android.view.Gravity;
import android.view.Menu;
import android.view.MenuItem;
import android.view.View;

/**
 * 화면 위쪽의 띠. 왼쪽에 그림 단추(뒤로 가기 등), 가운데에 제목, 오른쪽에 메뉴를 여는 "⋮"가
 * 있다. 메뉴 항목을 띠에 그림으로 늘어놓지는 않는다: 모두 "⋮" 안에 있다.
 */
public class Toolbar extends LinearLayout {
    public interface OnMenuItemClickListener {
        boolean onMenuItemClick(MenuItem item);
    }

    public static class LayoutParams extends LinearLayout.LayoutParams {
        public LayoutParams(int width, int height) {
            super(width, height);
        }

        public LayoutParams(int width, int height, int gravity) {
            super(width, height);
            this.gravity = gravity;
        }

        public LayoutParams(int gravity) {
            super(-2, -1);
            this.gravity = gravity;
        }

        public LayoutParams(android.view.ViewGroup.LayoutParams source) {
            super(source);
        }
    }

    private static final int TEXT = 0xffffffff;
    private final ImageView navigation;
    private final TextView title;
    private final TextView subtitle;
    private final TextView overflow;
    private Drawable navigationIcon;
    private CharSequence titleText;
    private CharSequence subtitleText;
    private OnMenuItemClickListener menuListener;

    public Toolbar(Context context) {
        this(context, null);
    }

    public Toolbar(Context context, AttributeSet attrs) {
        this(context, attrs, 0);
    }

    public Toolbar(Context context, AttributeSet attrs, int defStyleAttr) {
        super(context, attrs);
        setOrientation(HORIZONTAL);
        setGravity(Gravity.CENTER_VERTICAL);
        setMinimumHeight(48);
        navigation = new ImageView(context);
        navigation.setVisibility(GONE);
        navigation.setPadding(12, 12, 12, 12);
        super.addView(navigation, -1, new LinearLayout.LayoutParams(48, 48));

        LinearLayout texts = new LinearLayout(context);
        texts.setOrientation(VERTICAL);
        texts.setPadding(16, 0, 8, 0);
        title = new TextView(context);
        title.setTextSize(18);
        title.setTextColor(TEXT);
        title.setSingleLine(true);
        texts.addView(title);
        subtitle = new TextView(context);
        subtitle.setTextSize(12);
        subtitle.setTextColor(TEXT);
        subtitle.setSingleLine(true);
        subtitle.setVisibility(GONE);
        texts.addView(subtitle);
        super.addView(texts, -1, new LinearLayout.LayoutParams(0, -2, 1f));

        overflow = new TextView(context);
        overflow.setText("\u22ee");
        overflow.setTextSize(20);
        overflow.setTextColor(TEXT);
        overflow.setGravity(Gravity.CENTER);
        overflow.setVisibility(GONE);
        overflow.setOnClickListener(new OnClickListener() {
            public void onClick(View v) {
                showOverflowMenu();
            }
        });
        super.addView(overflow, -1, new LinearLayout.LayoutParams(48, 48));
    }

    /** 화면(Activity)의 띠로 쓰일 때: 바탕을 칠하고, 제목을 앱 이름으로 하고, "⋮"를 보인다. */
    public void asActionBar(Activity activity) {
        setBackgroundColor(0xff37474f);
        if (titleText == null) {
            setTitle(activity.getTitle());
        }
        overflow.setVisibility(VISIBLE);
        android.app.ActionBar.attach(activity, this);
    }

    private View custom;

    /** 띠 안에 앱의 뷰를 넣는다 (제목과 "⋮" 사이). */
    public void setCustomView(View view) {
        if (custom != null) {
            removeView(custom);
        }
        custom = view;
        if (view != null && view.getParent() == null) {
            super.addView(view, getChildCount() - 1, new LinearLayout.LayoutParams(-2, -2));
        }
    }

    public void setTitle(int resId) {
        setTitle(getContext().getText(resId));
    }

    public void setTitle(CharSequence text) {
        titleText = text;
        title.setText(text == null ? "" : text);
    }

    public CharSequence getTitle() {
        return titleText;
    }

    public void setSubtitle(int resId) {
        setSubtitle(getContext().getText(resId));
    }

    public void setSubtitle(CharSequence text) {
        subtitleText = text;
        subtitle.setText(text == null ? "" : text);
        subtitle.setVisibility(text == null || text.length() == 0 ? GONE : VISIBLE);
    }

    public CharSequence getSubtitle() {
        return subtitleText;
    }

    public void setTitleTextColor(int color) {
        title.setTextColor(color);
        overflow.setTextColor(color);
    }

    public void setSubtitleTextColor(int color) {
        subtitle.setTextColor(color);
    }

    public void setTitleTextAppearance(Context context, int resId) {
    }

    public void setSubtitleTextAppearance(Context context, int resId) {
    }

    public void setNavigationIcon(int resId) {
        setNavigationIcon(resId == 0 ? null : getContext().getResources().getDrawable(resId));
    }

    public void setNavigationIcon(Drawable icon) {
        navigationIcon = icon;
        navigation.setImageDrawable(icon);
        navigation.setVisibility(icon == null ? GONE : VISIBLE);
    }

    public Drawable getNavigationIcon() {
        return navigationIcon;
    }

    public void setNavigationOnClickListener(OnClickListener listener) {
        navigation.setOnClickListener(listener);
    }

    public void setNavigationContentDescription(int resId) {
    }

    public void setNavigationContentDescription(CharSequence description) {
    }

    public CharSequence getNavigationContentDescription() {
        return null;
    }

    public void setLogo(int resId) {
    }

    public void setLogo(Drawable drawable) {
    }

    public Drawable getLogo() {
        return null;
    }

    public void setLogoDescription(int resId) {
    }

    public void setLogoDescription(CharSequence description) {
    }

    public void setOverflowIcon(Drawable icon) {
    }

    public Drawable getOverflowIcon() {
        return null;
    }

    public void setPopupTheme(int resId) {
    }

    public int getPopupTheme() {
        return 0;
    }

    public void setContentInsetsAbsolute(int left, int right) {
    }

    public void setContentInsetsRelative(int start, int end) {
    }

    public int getContentInsetStart() {
        return 0;
    }

    public int getContentInsetEnd() {
        return 0;
    }

    public int getContentInsetLeft() {
        return 0;
    }

    public int getContentInsetRight() {
        return 0;
    }

    public void setOnMenuItemClickListener(OnMenuItemClickListener listener) {
        menuListener = listener;
    }

    /** 띠만의 메뉴는 없다: 화면의 옵션 메뉴를 쓴다. */
    public Menu getMenu() {
        return null;
    }

    public void inflateMenu(int resId) {
        dev.meari.android.Host.notice("Toolbar.inflateMenu");
    }

    public boolean showOverflowMenu() {
        Context context = getContext();
        if (context instanceof Activity) {
            ((Activity) context).openOptionsMenu();
            return true;
        }
        return false;
    }

    public boolean hideOverflowMenu() {
        return false;
    }

    public boolean isOverflowMenuShowing() {
        return false;
    }

    public void dismissPopupMenus() {
    }

    public boolean hasExpandedActionView() {
        return false;
    }

    public void collapseActionView() {
    }
}
