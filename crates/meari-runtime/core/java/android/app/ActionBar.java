/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import dev.meari.android.Host;

/**
 * 화면 위쪽의 제목 띠. 메아리의 앱 창에는 이 띠가 없어서 `Activity.getActionBar()`는 null을
 * 돌려준다. 이 클래스는 앱의 코드가 가리킬 수 있게 이름과 메서드만 둔 것이다.
 */
public abstract class ActionBar {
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
}
