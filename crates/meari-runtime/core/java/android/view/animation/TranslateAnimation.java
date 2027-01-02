/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

/** 자리를 옮기는 움직임. 메아리는 옛 방식의 움직임을 그리지 않는다: 알림만 제때 온다. */
public class TranslateAnimation extends Animation {
    public TranslateAnimation(android.content.Context context, android.util.AttributeSet attrs) {
        super(context, attrs);
    }

    public TranslateAnimation(float fromXDelta, float toXDelta, float fromYDelta,
            float toYDelta) {
    }

    public TranslateAnimation(int fromXType, float fromXValue, int toXType, float toXValue,
            int fromYType, float fromYValue, int toYType, float toYValue) {
    }
}
