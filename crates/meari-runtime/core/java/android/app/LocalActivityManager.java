/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

/** 화면 안에 다른 화면을 품는 옛 도구. 메아리에서는 탭(TabHost)이 그 일을 스스로 한다. */
public class LocalActivityManager {
    public LocalActivityManager(Activity parent, boolean singleMode) {
    }

    public void dispatchCreate(android.os.Bundle state) {
    }

    public void dispatchResume() {
    }

    public void dispatchPause(boolean finishing) {
    }

    public void dispatchStop() {
    }

    public void dispatchDestroy(boolean finishing) {
    }

    public android.os.Bundle saveInstanceState() {
        return null;
    }

    public Activity getCurrentActivity() {
        return null;
    }
}
