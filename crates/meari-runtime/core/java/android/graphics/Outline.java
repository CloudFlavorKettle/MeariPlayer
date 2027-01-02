/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 뷰의 윤곽(그림자와 잘라 내기에 쓰인다). 메아리는 그림자를 그리지 않아서 값을 담기만 한다. */
public final class Outline {
    private final Rect rect = new Rect();
    private float radius;
    private float alpha = 1f;
    private boolean empty = true;

    public Outline() {
    }

    public Outline(Outline src) {
        set(src);
    }

    public void setEmpty() {
        rect.setEmpty();
        radius = 0;
        empty = true;
    }

    public boolean isEmpty() { return empty; }
    public boolean canClip() { return true; }
    public void setAlpha(float alpha) { this.alpha = alpha; }
    public float getAlpha() { return alpha; }
    public float getRadius() { return radius; }

    public boolean getRect(Rect outRect) {
        outRect.set(rect);
        return !empty;
    }

    public void set(Outline src) {
        rect.set(src.rect);
        radius = src.radius;
        alpha = src.alpha;
        empty = src.empty;
    }

    public void setRect(int left, int top, int right, int bottom) {
        setRoundRect(left, top, right, bottom, 0f);
    }

    public void setRect(Rect rect) {
        setRect(rect.left, rect.top, rect.right, rect.bottom);
    }

    public void setRoundRect(int left, int top, int right, int bottom, float radius) {
        if (left >= right || top >= bottom) {
            setEmpty();
            return;
        }
        rect.set(left, top, right, bottom);
        this.radius = radius;
        empty = false;
    }

    public void setRoundRect(Rect rect, float radius) {
        setRoundRect(rect.left, rect.top, rect.right, rect.bottom, radius);
    }

    public void setOval(int left, int top, int right, int bottom) {
        setRoundRect(left, top, right, bottom, (bottom - top) / 2f);
    }

    public void setOval(Rect rect) {
        setOval(rect.left, rect.top, rect.right, rect.bottom);
    }

    public void setConvexPath(Path convexPath) {
        RectF bounds = new RectF();
        convexPath.computeBounds(bounds, false);
        setRoundRect((int) bounds.left, (int) bounds.top, (int) bounds.right, (int) bounds.bottom, 0f);
    }

    public void offset(int dx, int dy) {
        rect.offset(dx, dy);
    }
}
