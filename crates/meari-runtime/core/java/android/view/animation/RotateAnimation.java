/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

/** 도는 움직임. */
public class RotateAnimation extends Animation {
    private float from;
    private float to;
    private int pivotXType = ABSOLUTE;
    private int pivotYType = ABSOLUTE;
    private float pivotX;
    private float pivotY;

    public RotateAnimation(android.content.Context context, android.util.AttributeSet attrs) {
        super(context, attrs);
        if (attrs != null) {
            from = attrs.getAttributeFloatValue(null, "fromDegrees", 0.0f);
            to = attrs.getAttributeFloatValue(null, "toDegrees", 0.0f);
        }
        float[] value = amount(attrs, "pivotX", 0);
        pivotXType = (int) value[0];
        pivotX = value[1];
        value = amount(attrs, "pivotY", 0);
        pivotYType = (int) value[0];
        pivotY = value[1];
    }

    public RotateAnimation(float fromDegrees, float toDegrees) {
        from = fromDegrees;
        to = toDegrees;
    }

    public RotateAnimation(float fromDegrees, float toDegrees, float pivotX, float pivotY) {
        this(fromDegrees, toDegrees);
        this.pivotX = pivotX;
        this.pivotY = pivotY;
    }

    public RotateAnimation(float fromDegrees, float toDegrees, int pivotXType,
            float pivotXValue, int pivotYType, float pivotYValue) {
        this(fromDegrees, toDegrees);
        this.pivotXType = pivotXType;
        this.pivotYType = pivotYType;
        pivotX = pivotXValue;
        pivotY = pivotYValue;
    }

    protected void shapeAt(float time, float[] shape, int width, int height, int parentWidth,
            int parentHeight) {
        double angle = Math.toRadians(from + (to - from) * time);
        float cos = (float) Math.cos(angle);
        float sin = (float) Math.sin(angle);
        float px = resolve(pivotXType, pivotX, width, parentWidth);
        float py = resolve(pivotYType, pivotY, height, parentHeight);
        // 시계 방향으로 돌린다: (x, y) → (cos·x − sin·y, sin·x + cos·y), 가운데는 제자리.
        then(shape, cos, sin, -sin, cos, px - cos * px + sin * py, py - sin * px - cos * py);
    }
}
