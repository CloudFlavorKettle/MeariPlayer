/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

/** 다른 화면들을 품는 화면 (옛 방식). */
public class ActivityGroup extends Activity {
    private final LocalActivityManager manager = new LocalActivityManager(this, true);

    public ActivityGroup() {
    }

    public ActivityGroup(boolean singleActivityMode) {
    }

    public Activity getCurrentActivity() {
        return null;
    }

    public final LocalActivityManager getLocalActivityManager() {
        return manager;
    }
}
