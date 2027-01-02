/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable.shapes;

import android.graphics.Canvas;
import android.graphics.Paint;

/** ShapeDrawable이 그리는 도형 하나. */
public abstract class Shape implements Cloneable {
    private float width;
    private float height;

    public final float getWidth() {
        return width;
    }

    public final float getHeight() {
        return height;
    }

    public abstract void draw(Canvas canvas, Paint paint);

    public final void resize(float width, float height) {
        width = Math.max(0, width);
        height = Math.max(0, height);
        if (this.width != width || this.height != height) {
            this.width = width;
            this.height = height;
            onResize(width, height);
        }
    }

    public boolean hasAlpha() {
        return true;
    }

    protected void onResize(float width, float height) {
    }

    @Override
    public Shape clone() throws CloneNotSupportedException {
        return (Shape) super.clone();
    }
}
