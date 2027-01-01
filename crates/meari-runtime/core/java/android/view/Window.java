/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import dev.meari.android.Host;

/**
 * Activity의 창. 메아리에서 창의 꾸밈(제목 줄, 전체 화면, 화면 켜 두기)은 윈도우의 것이라
 * 앱이 바꿀 수 없다. 요청은 받아서 적어 두기만 한다.
 */
public class Window {
    public static final int FEATURE_NO_TITLE = 1;

    private int flags;

    public Window() {
    }

    public void addFlags(int flags) {
        setFlags(flags, flags);
    }

    public void clearFlags(int flags) {
        setFlags(0, flags);
    }

    public void setFlags(int flags, int mask) {
        Host.notice("Window.setFlags (창의 꾸밈은 윈도우의 것이라 바뀌지 않음)");
        this.flags = (this.flags & ~mask) | (flags & mask);
    }

    /** 창의 맨 바깥 뷰. 메아리에서는 화면의 내용 뷰(없으면 빈 뷰)다. */
    public View getDecorView() {
        return Host.decorView();
    }

    public void setNavigationBarColor(int color) {
        Host.notice("Window.setNavigationBarColor");
    }

    public void setStatusBarColor(int color) {
        Host.notice("Window.setStatusBarColor");
    }

    public boolean requestFeature(int featureId) {
        return true;
    }
}
