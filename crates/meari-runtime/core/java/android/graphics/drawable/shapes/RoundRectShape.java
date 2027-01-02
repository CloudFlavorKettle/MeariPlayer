/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable.shapes;

import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.RectF;

/**
 * 모서리가 둥근 네모. 메아리는 모서리마다 다른 둥글기를 그리지 않는다: 첫 모서리의 값을 네
 * 모서리에 쓴다. 안쪽을 파내는 것(inset)은 없다.
 */
public class RoundRectShape extends RectShape {
    private final float radiusX;
    private final float radiusY;

    public RoundRectShape(float[] outerRadii, RectF inset, float[] innerRadii) {
        radiusX = outerRadii != null && outerRadii.length >= 2 ? outerRadii[0] : 0;
        radiusY = outerRadii != null && outerRadii.length >= 2 ? outerRadii[1] : 0;
    }

    @Override
    public void draw(Canvas canvas, Paint paint) {
        canvas.drawRoundRect(rect(), radiusX, radiusY, paint);
    }
}
