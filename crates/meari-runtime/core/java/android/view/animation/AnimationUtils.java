/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

import dev.meari.android.Host;

/** 움직임 도구들. 메아리는 움직임 XML을 읽지 않는다: 길이 0인 움직임을 준다 (알림은 온다). */
public class AnimationUtils {
    public static Animation loadAnimation(android.content.Context context, int id) {
        Host.notice("AnimationUtils.loadAnimation");
        return new AlphaAnimation(1.0f, 1.0f);
    }

    public static Interpolator loadInterpolator(android.content.Context context, int id) {
        return new AccelerateDecelerateInterpolator();
    }

    public static long currentAnimationTimeMillis() {
        return android.os.SystemClock.uptimeMillis();
    }
}
