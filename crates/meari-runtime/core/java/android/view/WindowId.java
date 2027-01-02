/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

/** 창 하나를 가리키는 표. 메아리에서는 앱마다 창이 하나다. */
public class WindowId {
    static final WindowId ONLY = new WindowId();

    WindowId() {
    }

    public boolean isFocused() {
        return true;
    }

    public static abstract class FocusObserver {
        public abstract void onFocusGained(WindowId token);

        public abstract void onFocusLost(WindowId token);
    }

    public void registerFocusObserver(FocusObserver observer) {
    }

    public void unregisterFocusObserver(FocusObserver observer) {
    }
}
