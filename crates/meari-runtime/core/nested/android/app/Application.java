/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 *
 * 바깥 클래스는 런타임이 Rust로 구현한다. 이 파일에서는 안쪽 클래스들만 core.dex에
 * 들어가고, 바깥 클래스는 컴파일을 위한 빈 껍데기다.
 */
package android.app;

import android.os.Bundle;

public class Application {
    /** 화면(Activity)마다의 생명주기를 앱 전체에서 지켜보는 것. */
    public interface ActivityLifecycleCallbacks {
        void onActivityCreated(Activity activity, Bundle savedInstanceState);

        void onActivityStarted(Activity activity);

        void onActivityResumed(Activity activity);

        void onActivityPaused(Activity activity);

        void onActivityStopped(Activity activity);

        void onActivitySaveInstanceState(Activity activity, Bundle outState);

        void onActivityDestroyed(Activity activity);
    }

    /** 도우미 앱에 넘길 자료를 달라는 것. 메아리에서는 부르지 않는다. */
    public interface OnProvideAssistDataListener {
        void onProvideAssistData(Activity activity, Bundle data);
    }
}
