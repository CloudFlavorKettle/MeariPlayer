/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

/** 돌리는 움직임. 메아리는 옛 방식의 움직임을 그리지 않는다: 알림만 제때 온다. */
public class RotateAnimation extends Animation {
    public RotateAnimation(android.content.Context context, android.util.AttributeSet attrs) {
        super(context, attrs);
    }

    public RotateAnimation(float fromDegrees, float toDegrees) {
    }

    public RotateAnimation(float fromDegrees, float toDegrees, float pivotX, float pivotY) {
    }

    public RotateAnimation(float fromDegrees, float toDegrees, int pivotXType,
            float pivotXValue, int pivotYType, float pivotYValue) {
    }
}
