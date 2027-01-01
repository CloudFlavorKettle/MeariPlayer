/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

/**
 * 창의 가장자리에서 시스템(상태 띠 등)이 차지하는 자리. 메아리의 앱 창에는 그런 것이 없어
 * 모두 0이다.
 */
public final class WindowInsets {
    public int getSystemWindowInsetLeft() {
        return 0;
    }

    public int getSystemWindowInsetTop() {
        return 0;
    }

    public int getSystemWindowInsetRight() {
        return 0;
    }

    public int getSystemWindowInsetBottom() {
        return 0;
    }

    public boolean hasSystemWindowInsets() {
        return false;
    }

    public boolean isConsumed() {
        return true;
    }

    public WindowInsets consumeSystemWindowInsets() {
        return this;
    }
}
