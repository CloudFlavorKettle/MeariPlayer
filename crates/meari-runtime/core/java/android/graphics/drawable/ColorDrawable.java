/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable;

import android.graphics.Canvas;

/** 색 하나로 칠하는 것. */
public class ColorDrawable extends Drawable {
    private int color;

    public ColorDrawable() {
    }

    public ColorDrawable(int color) {
        this.color = color;
    }

    public int getColor() {
        return color;
    }

    public void setColor(int color) {
        this.color = color;
        invalidateSelf();
    }

    @Override
    public void setAlpha(int alpha) {
        color = (color & 0x00FFFFFF) | (alpha << 24);
    }

    @Override
    public int getAlpha() {
        return color >>> 24;
    }

    @Override
    public void draw(Canvas canvas) {
        if ((color >>> 24) != 0) {
            android.graphics.Paint paint = new android.graphics.Paint();
            paint.setColor(color);
            canvas.drawRect(getBounds(), paint);
        }
    }
}
