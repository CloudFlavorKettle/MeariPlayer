/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import dev.meari.android.Host;

/**
 * 화면 위쪽의 제목 띠. 메아리의 앱 창에는 이 띠가 없어서 띠는 보이지 않는다.
 * `Activity.getActionBar()`는 앱이 띠에 하는 말(제목, 단추 등)을 받아 주기만 하는 것을 돌려준다.
 */
public abstract class ActionBar {
    private static ActionBar inert;

    /** 런타임이 부른다: 하는 일 없이 말을 받아 주기만 하는 띠. */
    static ActionBar inert() {
        if (inert == null) {
            inert = new ActionBar() {
            };
        }
        return inert;
    }

    public void hide() {
        Host.notice("ActionBar.hide");
    }

    public void show() {
        Host.notice("ActionBar.show");
    }

    public boolean isShowing() {
        return false;
    }

    public void setTitle(CharSequence title) {
        Host.notice("ActionBar.setTitle");
    }

    public void setSubtitle(CharSequence subtitle) {
        Host.notice("ActionBar.setSubtitle");
    }

    public void setDisplayHomeAsUpEnabled(boolean showHomeAsUp) {
        Host.notice("ActionBar.setDisplayHomeAsUpEnabled");
    }

    public void setDisplayShowTitleEnabled(boolean showTitle) {
        Host.notice("ActionBar.setDisplayShowTitleEnabled");
    }

    // 아래 것들도 받기만 한다: 띠가 보이지 않는다.

    public void setTitle(int resId) {
        Host.notice("ActionBar.setTitle");
    }

    public void setSubtitle(int resId) {
        Host.notice("ActionBar.setSubtitle");
    }

    public CharSequence getTitle() {
        return null;
    }

    public CharSequence getSubtitle() {
        return null;
    }

    public void setCustomView(android.view.View view) {
        Host.notice("ActionBar.setCustomView");
    }

    public void setCustomView(int resId) {
        Host.notice("ActionBar.setCustomView");
    }

    public android.view.View getCustomView() {
        return null;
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
        return null;
    }
}
