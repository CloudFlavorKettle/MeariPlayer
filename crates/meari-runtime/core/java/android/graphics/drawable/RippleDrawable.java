/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable;

import android.content.res.ColorStateList;

/**
 * 누르면 물결이 퍼지는 바탕. 메아리에는 그 움직임이 없다: 안에 든 그릴 것(content)만 그린다.
 */
public class RippleDrawable extends LayerDrawable {
    public static final int RADIUS_AUTO = -1;

    private ColorStateList color;
    private int radius = RADIUS_AUTO;

    public RippleDrawable(ColorStateList color, Drawable content, Drawable mask) {
        super(content != null ? new Drawable[] {content} : new Drawable[0]);
        this.color = color;
    }

    public void setColor(ColorStateList color) {
        this.color = color;
    }

    public void setRadius(int radius) {
        this.radius = radius;
    }

    public int getRadius() {
        return radius;
    }

    public void setHotspot(float x, float y) {
    }
}
