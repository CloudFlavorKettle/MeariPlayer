/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

/** 커지거나 작아지는 움직임. */
public class ScaleAnimation extends Animation {
    private float fromX = 1;
    private float toX = 1;
    private float fromY = 1;
    private float toY = 1;
    private int pivotXType = ABSOLUTE;
    private int pivotYType = ABSOLUTE;
    private float pivotX;
    private float pivotY;

    public ScaleAnimation(android.content.Context context, android.util.AttributeSet attrs) {
        super(context, attrs);
        if (attrs != null) {
            fromX = attrs.getAttributeFloatValue(null, "fromXScale", 1.0f);
            toX = attrs.getAttributeFloatValue(null, "toXScale", 1.0f);
            fromY = attrs.getAttributeFloatValue(null, "fromYScale", 1.0f);
            toY = attrs.getAttributeFloatValue(null, "toYScale", 1.0f);
        }
        float[] value = amount(attrs, "pivotX", 0);
        pivotXType = (int) value[0];
        pivotX = value[1];
        value = amount(attrs, "pivotY", 0);
        pivotYType = (int) value[0];
        pivotY = value[1];
    }

    public ScaleAnimation(float fromX, float toX, float fromY, float toY) {
        this.fromX = fromX;
        this.toX = toX;
        this.fromY = fromY;
        this.toY = toY;
    }

    public ScaleAnimation(float fromX, float toX, float fromY, float toY, float pivotX,
            float pivotY) {
        this(fromX, toX, fromY, toY);
        this.pivotX = pivotX;
        this.pivotY = pivotY;
    }

    public ScaleAnimation(float fromX, float toX, float fromY, float toY, int pivotXType,
            float pivotXValue, int pivotYType, float pivotYValue) {
        this(fromX, toX, fromY, toY);
        this.pivotXType = pivotXType;
        this.pivotYType = pivotYType;
        pivotX = pivotXValue;
        pivotY = pivotYValue;
    }

    protected void shapeAt(float time, float[] shape, int width, int height, int parentWidth,
            int parentHeight) {
        float sx = fromX + (toX - fromX) * time;
        float sy = fromY + (toY - fromY) * time;
        float px = resolve(pivotXType, pivotX, width, parentWidth);
        float py = resolve(pivotYType, pivotY, height, parentHeight);
        then(shape, sx, 0, 0, sy, px - sx * px, py - sy * py);
    }
}
