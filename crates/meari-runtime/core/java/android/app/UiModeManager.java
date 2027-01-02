/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

/** 밤 모드·차 모드 같은 화면 방식. 메아리는 보통 방식이고 밤 모드는 꺼져 있다고 답한다. */
public class UiModeManager {
    public static final int MODE_NIGHT_AUTO = 0;
    public static final int MODE_NIGHT_NO = 1;
    public static final int MODE_NIGHT_YES = 2;
    public static final int ENABLE_CAR_MODE_GO_CAR_HOME = 1;
    public static final int DISABLE_CAR_MODE_GO_HOME = 1;

    private int nightMode = MODE_NIGHT_NO;

    public int getCurrentModeType() {
        return 1;
    }

    public int getNightMode() {
        return nightMode;
    }

    /** 기억만 한다 (화면은 바뀌지 않는다). */
    public void setNightMode(int mode) {
        nightMode = mode;
    }

    public void enableCarMode(int flags) {
    }

    public void disableCarMode(int flags) {
    }
}
