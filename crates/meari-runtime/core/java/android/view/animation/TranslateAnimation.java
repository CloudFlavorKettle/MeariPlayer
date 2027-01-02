/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

/** 옮겨 가는 움직임. */
public class TranslateAnimation extends Animation {
    private int fromXType = ABSOLUTE;
    private int toXType = ABSOLUTE;
    private int fromYType = ABSOLUTE;
    private int toYType = ABSOLUTE;
    private float fromX;
    private float toX;
    private float fromY;
    private float toY;

    public TranslateAnimation(android.content.Context context, android.util.AttributeSet attrs) {
        super(context, attrs);
        float[] value = amount(attrs, "fromXDelta", 0);
        fromXType = (int) value[0];
        fromX = value[1];
        value = amount(attrs, "toXDelta", 0);
        toXType = (int) value[0];
        toX = value[1];
        value = amount(attrs, "fromYDelta", 0);
        fromYType = (int) value[0];
        fromY = value[1];
        value = amount(attrs, "toYDelta", 0);
        toYType = (int) value[0];
        toY = value[1];
    }

    public TranslateAnimation(float fromXDelta, float toXDelta, float fromYDelta,
            float toYDelta) {
        fromX = fromXDelta;
        toX = toXDelta;
        fromY = fromYDelta;
        toY = toYDelta;
    }

    public TranslateAnimation(int fromXType, float fromXValue, int toXType, float toXValue,
            int fromYType, float fromYValue, int toYType, float toYValue) {
        this.fromXType = fromXType;
        this.toXType = toXType;
        this.fromYType = fromYType;
        this.toYType = toYType;
        fromX = fromXValue;
        toX = toXValue;
        fromY = fromYValue;
        toY = toYValue;
    }

    protected void shapeAt(float time, float[] shape, int width, int height, int parentWidth,
            int parentHeight) {
        float x0 = resolve(fromXType, fromX, width, parentWidth);
        float x1 = resolve(toXType, toX, width, parentWidth);
        float y0 = resolve(fromYType, fromY, height, parentHeight);
        float y1 = resolve(toYType, toY, height, parentHeight);
        then(shape, 1, 0, 0, 1, x0 + (x1 - x0) * time, y0 + (y1 - y0) * time);
    }
}
