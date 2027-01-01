/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 네 변의 자리로 나타낸 사각형 (소수). */
public class RectF {
    public float left;
    public float top;
    public float right;
    public float bottom;

    public RectF() {
    }

    public RectF(float left, float top, float right, float bottom) {
        set(left, top, right, bottom);
    }

    public RectF(RectF other) {
        if (other != null) {
            set(other.left, other.top, other.right, other.bottom);
        }
    }

    public RectF(Rect other) {
        if (other != null) {
            set(other.left, other.top, other.right, other.bottom);
        }
    }

    public void set(float left, float top, float right, float bottom) {
        this.left = left;
        this.top = top;
        this.right = right;
        this.bottom = bottom;
    }

    public void set(RectF other) {
        set(other.left, other.top, other.right, other.bottom);
    }

    public void set(Rect other) {
        set(other.left, other.top, other.right, other.bottom);
    }

    public void setEmpty() {
        set(0, 0, 0, 0);
    }

    public final float width() {
        return right - left;
    }

    public final float height() {
        return bottom - top;
    }

    public final float centerX() {
        return (left + right) * 0.5f;
    }

    public final float centerY() {
        return (top + bottom) * 0.5f;
    }

    public final boolean isEmpty() {
        return left >= right || top >= bottom;
    }

    public void offset(float dx, float dy) {
        set(left + dx, top + dy, right + dx, bottom + dy);
    }

    public void offsetTo(float newLeft, float newTop) {
        offset(newLeft - left, newTop - top);
    }

    public void inset(float dx, float dy) {
        set(left + dx, top + dy, right - dx, bottom - dy);
    }

    public boolean contains(float x, float y) {
        return left < right && top < bottom && x >= left && x < right && y >= top && y < bottom;
    }

    /** 이 사각형과 겹치면 겹친 부분으로 줄이고 true. 겹치지 않으면 그대로 두고 false. */
    public boolean intersect(float left, float top, float right, float bottom) {
        if (this.left < right && left < this.right && this.top < bottom && top < this.bottom) {
            set(Math.max(this.left, left), Math.max(this.top, top), Math.min(this.right, right),
                    Math.min(this.bottom, bottom));
            return true;
        }
        return false;
    }

    public boolean intersect(RectF other) {
        return intersect(other.left, other.top, other.right, other.bottom);
    }

    public static boolean intersects(RectF a, RectF b) {
        return a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
    }

    /** 두 사각형을 모두 담는 크기로 넓힌다. 빈 사각형은 세지 않는다. */
    public void union(float left, float top, float right, float bottom) {
        if (left < right && top < bottom) {
            if (isEmpty()) {
                set(left, top, right, bottom);
            } else {
                set(Math.min(this.left, left), Math.min(this.top, top),
                        Math.max(this.right, right), Math.max(this.bottom, bottom));
            }
        }
    }

    public void union(RectF other) {
        union(other.left, other.top, other.right, other.bottom);
    }

    @Override
    public boolean equals(Object object) {
        if (this == object) {
            return true;
        }
        if (object == null || getClass() != object.getClass()) {
            return false;
        }
        RectF other = (RectF) object;
        return left == other.left && top == other.top && right == other.right
                && bottom == other.bottom;
    }

    @Override
    public int hashCode() {
        int result = Float.floatToIntBits(left);
        result = 31 * result + Float.floatToIntBits(top);
        result = 31 * result + Float.floatToIntBits(right);
        result = 31 * result + Float.floatToIntBits(bottom);
        return result;
    }

    @Override
    public String toString() {
        return "RectF(" + left + ", " + top + ", " + right + ", " + bottom + ")";
    }
}
