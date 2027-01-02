/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

/** 서서히 나타나거나 사라지는 움직임. */
public class AlphaAnimation extends Animation {
    private float from = 1;
    private float to = 1;

    public AlphaAnimation(android.content.Context context, android.util.AttributeSet attrs) {
        super(context, attrs);
        if (attrs != null) {
            from = attrs.getAttributeFloatValue(null, "fromAlpha", 1.0f);
            to = attrs.getAttributeFloatValue(null, "toAlpha", 1.0f);
        }
    }

    public AlphaAnimation(float fromAlpha, float toAlpha) {
        from = fromAlpha;
        to = toAlpha;
    }

    protected void shapeAt(float time, float[] shape, int width, int height, int parentWidth,
            int parentHeight) {
        shape[0] *= Math.max(0, Math.min(1, from + (to - from) * time));
    }

    public boolean willChangeTransformationMatrix() {
        return false;
    }

    public boolean willChangeBounds() {
        return false;
    }
}
