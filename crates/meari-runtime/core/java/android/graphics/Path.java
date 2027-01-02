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

    /** 지금 자리에서 잰 만큼 떨어진 곳으로 (조절점도 지금 자리에서 잰다). */
    public native void rQuadTo(float dx1, float dy1, float dx2, float dy2);

    public native void rCubicTo(float x1, float y1, float x2, float y2, float x3, float y3);

    public native void cubicTo(float x1, float y1, float x2, float y2, float x3, float y3);

    public native void close();

    /** 여섯 숫자(a, b, c, d, e, f: x' = a·x + c·y + e, y' = b·x + d·y + f)로 모든 점을 옮긴다. */
    private native void nTransform(float a, float b, float c, float d, float e, float f);

    /** 점들을 에워싸는 네모(왼쪽, 위, 오른쪽, 아래)를 `out`에 적는다. */
    private native void nBounds(float[] out);

    /** 곧은 선들로 편 것: 선마다 [점의 수, 닫혔으면 1, x, y, …]. PathMeasure가 쓴다. */
    native float[] nFlatten();

    /** 두 경로를 셈하는 방식 (합치기, 겹친 곳만 등). */
    public enum Op {
        DIFFERENCE, INTERSECT, UNION, XOR, REVERSE_DIFFERENCE
    }

    /**
     * 경로끼리의 셈. 메아리는 합치기(UNION)만 하고(두 경로를 함께 담는다), 나머지는 하지 않고
     * 폰에서 셈에 실패했을 때처럼 false를 돌려준다.
     */
    public boolean op(Path path, Op op) {
        if (op == Op.UNION) {
            addPath(path);
            return true;
        }
        dev.meari.android.Host.notice("Path.op(" + op + ") (경로끼리의 셈 없음)");
        return false;
    }

    public boolean op(Path path1, Path path2, Op op) {
        set(path1);
        return op(path2, op);
    }

    public boolean isConvex() {
        return false;
    }

    public boolean isRect(RectF rect) {
        return false;
    }

    public void incReserve(int extraPtCount) {
    }

    public void setLastPoint(float dx, float dy) {
        dev.meari.android.Host.notice("Path.setLastPoint");
    }

    public void transform(Matrix matrix) {
        float[] v = new float[9];
        matrix.getValues(v);
        nTransform(v[Matrix.MSCALE_X], v[Matrix.MSKEW_Y], v[Matrix.MSKEW_X], v[Matrix.MSCALE_Y],
                v[Matrix.MTRANS_X], v[Matrix.MTRANS_Y]);
    }

    private native void nAppend(Path source);

    /** 다른 경로를 이 경로에 덧붙인다. */
    public void addPath(Path src) {
        if (src == this) {
            src = new Path(src);
        }
        nAppend(src);
    }

    public void addPath(Path src, Matrix matrix) {
        if (matrix == null) {
            addPath(src);
            return;
        }
        Path moved = new Path();
        src.transform(matrix, moved);
        nAppend(moved);
    }

    public void addPath(Path src, float dx, float dy) {
        Path moved = new Path();
        src.offset(dx, dy, moved);
        nAppend(moved);
    }

    public void transform(Matrix matrix, Path dst) {
        if (dst == null || dst == this) {
            transform(matrix);
            return;
        }
        dst.set(this);
        dst.transform(matrix);
    }

    public void offset(float dx, float dy) {
        nTransform(1, 0, 0, 1, dx, dy);
    }

    public void offset(float dx, float dy, Path dst) {
        if (dst == null || dst == this) {
            offset(dx, dy);
            return;
        }
        dst.set(this);
        dst.offset(dx, dy);
    }

    /** 굽은 선은 그 조절점까지 넣어 센다 (폰에서 exact가 false일 때처럼 조금 넉넉하다). */
    public void computeBounds(RectF bounds, boolean exact) {
        float[] out = new float[4];
        nBounds(out);
        bounds.set(out[0], out[1], out[2], out[3]);
    }

    /** 모서리가 둥근 네모를 더한다. 모서리마다 굽은 선 하나로 그린다. */
    public void addRoundRect(float left, float top, float right, float bottom, float rx,
            float ry, Direction dir) {
        float[] radii = {rx, ry, rx, ry, rx, ry, rx, ry};
        addRoundRect(left, top, right, bottom, radii, dir);
    }

    public void addRoundRect(RectF rect, float rx, float ry, Direction dir) {
        addRoundRect(rect.left, rect.top, rect.right, rect.bottom, rx, ry, dir);
    }

    public void addRoundRect(RectF rect, float[] radii, Direction dir) {
        addRoundRect(rect.left, rect.top, rect.right, rect.bottom, radii, dir);
    }

    /** radii는 모서리 넷(왼쪽 위부터 시계 방향)의 가로·세로 반지름 여덟 개다. */
    public void addRoundRect(float left, float top, float right, float bottom, float[] radii,
            Direction dir) {
        if (radii == null || radii.length < 8) {
            throw new ArrayIndexOutOfBoundsException("radii[] needs 8 values");
        }
        float width = right - left;
        float height = bottom - top;
        if (width < 0 || height < 0) {
            return;
        }
        float[] r = new float[8];
        for (int i = 0; i < 8; i++) {
            float limit = (i % 2 == 0 ? width : height) / 2f;
            r[i] = Math.max(0f, Math.min(radii[i], limit));
        }
        // 원의 4분의 1을 굽은 선 하나로 그릴 때 조절점이 놓이는 비율.
        final float k = 0.5522848f;
        // 시계 방향으로 한 바퀴의 점들을 만든 뒤, 반대 방향이면 거꾸로 돈다.
        if (dir == Direction.CCW) {
            moveTo(left + r[0], top);
            cubicTo(left + r[0] * (1 - k), top, left, top + r[1] * (1 - k), left, top + r[1]);
            lineTo(left, bottom - r[7]);
            cubicTo(left, bottom - r[7] * (1 - k), left + r[6] * (1 - k), bottom,
                    left + r[6], bottom);
            lineTo(right - r[4], bottom);
            cubicTo(right - r[4] * (1 - k), bottom, right, bottom - r[5] * (1 - k),
                    right, bottom - r[5]);
            lineTo(right, top + r[3]);
            cubicTo(right, top + r[3] * (1 - k), right - r[2] * (1 - k), top, right - r[2], top);
        } else {
            moveTo(left + r[0], top);
            lineTo(right - r[2], top);
            cubicTo(right - r[2] * (1 - k), top, right, top + r[3] * (1 - k), right, top + r[3]);
            lineTo(right, bottom - r[5]);
            cubicTo(right, bottom - r[5] * (1 - k), right - r[4] * (1 - k), bottom,
                    right - r[4], bottom);
            lineTo(left + r[6], bottom);
            cubicTo(left + r[6] * (1 - k), bottom, left, bottom - r[7] * (1 - k),
                    left, bottom - r[7]);
            lineTo(left, top + r[1]);
            cubicTo(left, top + r[1] * (1 - k), left + r[0] * (1 - k), top, left + r[0], top);
        }
        close();
    }

    /**
     * 타원의 한 토막을 잇는다. 각도는 3시 방향이 0이고 시계 방향으로 커진다. 지금 자리에서
     * 토막의 시작점까지 선을 긋고(길이 비었거나 `forceMoveTo`이면 거기로 옮기고) 토막을 그린다.
     */
    public void arcTo(RectF oval, float startAngle, float sweepAngle, boolean forceMoveTo) {
        arcTo(oval.left, oval.top, oval.right, oval.bottom, startAngle, sweepAngle, forceMoveTo);
    }

    public void arcTo(RectF oval, float startAngle, float sweepAngle) {
        arcTo(oval.left, oval.top, oval.right, oval.bottom, startAngle, sweepAngle, false);
    }

    public void arcTo(float left, float top, float right, float bottom, float startAngle,
            float sweepAngle, boolean forceMoveTo) {
        double cx = (left + right) / 2.0;
        double cy = (top + bottom) / 2.0;
        double rx = (right - left) / 2.0;
        double ry = (bottom - top) / 2.0;
        if (sweepAngle > 360) {
            sweepAngle = 360;
        } else if (sweepAngle < -360) {
            sweepAngle = -360;
        }
        double from = Math.toRadians(startAngle);
        float x = (float) (cx + rx * Math.cos(from));
        float y = (float) (cy + ry * Math.sin(from));
        if (forceMoveTo || isEmpty()) {
            moveTo(x, y);
        } else {
            lineTo(x, y);
        }
        // 90도 이하의 토막마다 굽은 선 하나로 그린다.
        int pieces = (int) Math.ceil(Math.abs(sweepAngle) / 90.0);
        if (pieces == 0) {
            return;
        }
        double step = Math.toRadians(sweepAngle) / pieces;
        double k = 4.0 / 3.0 * Math.tan(step / 4.0);
        double angle = from;
        for (int i = 0; i < pieces; i++) {
            double next = angle + step;
            double cos0 = Math.cos(angle);
            double sin0 = Math.sin(angle);
            double cos1 = Math.cos(next);
            double sin1 = Math.sin(next);
            cubicTo((float) (cx + rx * (cos0 - k * sin0)), (float) (cy + ry * (sin0 + k * cos0)),
                    (float) (cx + rx * (cos1 + k * sin1)), (float) (cy + ry * (sin1 - k * cos1)),
                    (float) (cx + rx * cos1), (float) (cy + ry * sin1));
            angle = next;
        }
    }

    public void addArc(RectF oval, float startAngle, float sweepAngle) {
        arcTo(oval.left, oval.top, oval.right, oval.bottom, startAngle, sweepAngle, true);
    }

    public void addArc(float left, float top, float right, float bottom, float startAngle,
            float sweepAngle) {
        arcTo(left, top, right, bottom, startAngle, sweepAngle, true);
    }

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
