/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

/** 비침을 바꾸는 움직임. 메아리는 옛 방식의 움직임을 그리지 않는다: 알림만 제때 온다. */
public class AlphaAnimation extends Animation {
    public AlphaAnimation(android.content.Context context, android.util.AttributeSet attrs) {
        super(context, attrs);
    }

    public AlphaAnimation(float fromAlpha, float toAlpha) {
    }
}
