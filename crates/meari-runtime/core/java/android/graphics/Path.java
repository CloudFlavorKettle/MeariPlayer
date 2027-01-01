/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 선과 굽은 선으로 된 모양. 내용은 런타임이 쥐고 있다. */
public class Path {
    public enum Direction {
        CW, CCW
    }

    public enum FillType {
        WINDING, EVEN_ODD, INVERSE_WINDING, INVERSE_EVEN_ODD
    }

    private FillType fillType = FillType.WINDING;

    public Path() {
        nInit();
    }

    public Path(Path source) {
        nInit();
        if (source != null) {
            set(source);
        }
    }

    private native void nInit();

    private native void nSet(Path source);

    private native void nSetFillType(String name);

    private native void nAddOval(float left, float top, float right, float bottom,
            boolean clockwise);

    private native void nAddRect(float left, float top, float right, float bottom,
            boolean clockwise);

    public void set(Path source) {
        nSet(source);
        fillType = source.fillType;
    }

    public native void reset();

    public void rewind() {
        reset();
    }

    public native boolean isEmpty();

    public FillType getFillType() {
        return fillType;
    }

    public void setFillType(FillType type) {
        nSetFillType(type.name());
        fillType = type;
    }

    public native void moveTo(float x, float y);

    public native void rMoveTo(float dx, float dy);

    public native void lineTo(float x, float y);

    public native void rLineTo(float dx, float dy);

    public native void quadTo(float x1, float y1, float x2, float y2);

    public native void cubicTo(float x1, float y1, float x2, float y2, float x3, float y3);

    public native void close();

    public void addCircle(float x, float y, float radius, Direction direction) {
        nAddOval(x - radius, y - radius, x + radius, y + radius, direction == Direction.CW);
    }

    public void addOval(RectF oval, Direction direction) {
        nAddOval(oval.left, oval.top, oval.right, oval.bottom, direction == Direction.CW);
    }

    public void addRect(float left, float top, float right, float bottom, Direction direction) {
        nAddRect(left, top, right, bottom, direction == Direction.CW);
    }

    public void addRect(RectF rect, Direction direction) {
        nAddRect(rect.left, rect.top, rect.right, rect.bottom, direction == Direction.CW);
    }
}
