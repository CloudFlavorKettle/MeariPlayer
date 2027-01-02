/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

import java.util.ArrayList;

/**
 * 네모들을 모아 만든 넓이. 서로 겹치지 않는 네모들의 목록으로 담는다. 경로(Path)로 만든 넓이는
 * 그 경로를 에워싸는 네모로 어림한다.
 */
public class Region {
    public enum Op {
        DIFFERENCE, INTERSECT, UNION, XOR, REVERSE_DIFFERENCE, REPLACE
    }

    private ArrayList<Rect> rects = new ArrayList<Rect>();

    public Region() {
    }

    public Region(Region region) {
        set(region);
    }

    public Region(Rect r) {
        set(r);
    }

    public Region(int left, int top, int right, int bottom) {
        set(left, top, right, bottom);
    }

    public void setEmpty() {
        rects.clear();
    }

    public boolean set(Region region) {
        rects = copy(region.rects);
        return !rects.isEmpty();
    }

    public boolean set(Rect r) {
        return set(r.left, r.top, r.right, r.bottom);
    }

    public boolean set(int left, int top, int right, int bottom) {
        rects.clear();
        if (left < right && top < bottom) {
            rects.add(new Rect(left, top, right, bottom));
        }
        return !rects.isEmpty();
    }

    public boolean setPath(Path path, Region clip) {
        RectF bounds = new RectF();
        path.computeBounds(bounds, true);
        Region shape = new Region((int) Math.floor(bounds.left), (int) Math.floor(bounds.top),
                (int) Math.ceil(bounds.right), (int) Math.ceil(bounds.bottom));
        rects = intersect(shape.rects, clip.rects);
        return !rects.isEmpty();
    }

    public boolean isEmpty() {
        return rects.isEmpty();
    }

    public boolean isRect() {
        return rects.size() == 1;
    }

    public boolean isComplex() {
        return rects.size() > 1;
    }

    public Rect getBounds() {
        Rect out = new Rect();
        getBounds(out);
        return out;
    }

    public boolean getBounds(Rect out) {
        if (rects.isEmpty()) {
            out.set(0, 0, 0, 0);
            return false;
        }
        Rect first = rects.get(0);
        out.set(first.left, first.top, first.right, first.bottom);
        for (int i = 1; i < rects.size(); i++) {
            Rect r = rects.get(i);
            out.left = Math.min(out.left, r.left);
            out.top = Math.min(out.top, r.top);
            out.right = Math.max(out.right, r.right);
            out.bottom = Math.max(out.bottom, r.bottom);
        }
        return true;
    }

    public Path getBoundaryPath() {
        Path path = new Path();
        getBoundaryPath(path);
        return path;
    }

    public boolean getBoundaryPath(Path path) {
        path.reset();
        for (int i = 0; i < rects.size(); i++) {
            Rect r = rects.get(i);
            path.addRect(r.left, r.top, r.right, r.bottom, Path.Direction.CW);
        }
        return !rects.isEmpty();
    }

    public boolean contains(int x, int y) {
        for (int i = 0; i < rects.size(); i++) {
            Rect r = rects.get(i);
            if (x >= r.left && x < r.right && y >= r.top && y < r.bottom) {
                return true;
            }
        }
        return false;
    }

    public boolean quickContains(Rect r) {
        return quickContains(r.left, r.top, r.right, r.bottom);
    }

    public boolean quickContains(int left, int top, int right, int bottom) {
        if (rects.size() != 1) {
            return false;
        }
        Rect r = rects.get(0);
        return left >= r.left && top >= r.top && right <= r.right && bottom <= r.bottom;
    }

    public boolean quickReject(Rect r) {
        return quickReject(r.left, r.top, r.right, r.bottom);
    }

    public boolean quickReject(int left, int top, int right, int bottom) {
        Rect b = getBounds();
        return rects.isEmpty() || left >= b.right || right <= b.left || top >= b.bottom
                || bottom <= b.top;
    }

    public boolean quickReject(Region rgn) {
        return intersect(rects, rgn.rects).isEmpty();
    }

    public void translate(int dx, int dy) {
        translate(dx, dy, null);
    }

    public void translate(int dx, int dy, Region dst) {
        ArrayList<Rect> moved = copy(rects);
        for (int i = 0; i < moved.size(); i++) {
            moved.get(i).offset(dx, dy);
        }
        if (dst != null) {
            dst.rects = moved;
        } else {
            rects = moved;
        }
    }

    public final boolean union(Rect r) {
        return op(r, Op.UNION);
    }

    public boolean op(Rect r, Op op) {
        return op(r.left, r.top, r.right, r.bottom, op);
    }

    public boolean op(int left, int top, int right, int bottom, Op op) {
        return op(this, new Region(left, top, right, bottom), op);
    }

    public boolean op(Region region, Op op) {
        return op(this, region, op);
    }

    public boolean op(Rect rect, Region region, Op op) {
        return op(new Region(rect), region, op);
    }

    public boolean op(Region region1, Region region2, Op op) {
        ArrayList<Rect> a = region1.rects;
        ArrayList<Rect> b = region2.rects;
        ArrayList<Rect> out;
        switch (op) {
            case DIFFERENCE:
                out = subtract(a, b);
                break;
            case INTERSECT:
                out = intersect(a, b);
                break;
            case UNION:
                out = copy(a);
                out.addAll(subtract(b, a));
                break;
            case XOR:
                out = subtract(a, b);
                out.addAll(subtract(b, a));
                break;
            case REVERSE_DIFFERENCE:
                out = subtract(b, a);
                break;
            default:
                out = copy(b);
                break;
        }
        rects = out;
        return !rects.isEmpty();
    }

    private static ArrayList<Rect> copy(ArrayList<Rect> from) {
        ArrayList<Rect> out = new ArrayList<Rect>(from.size());
        for (int i = 0; i < from.size(); i++) {
            out.add(new Rect(from.get(i)));
        }
        return out;
    }

    private static ArrayList<Rect> intersect(ArrayList<Rect> a, ArrayList<Rect> b) {
        ArrayList<Rect> out = new ArrayList<Rect>();
        for (int i = 0; i < a.size(); i++) {
            for (int j = 0; j < b.size(); j++) {
                Rect x = a.get(i);
                Rect y = b.get(j);
                int l = Math.max(x.left, y.left);
                int t = Math.max(x.top, y.top);
                int r = Math.min(x.right, y.right);
                int bo = Math.min(x.bottom, y.bottom);
                if (l < r && t < bo) {
                    out.add(new Rect(l, t, r, bo));
                }
            }
        }
        return out;
    }

    /** a에서 b를 뺀 것. 네모에서 네모를 빼면 네모가 넷까지 남는다. */
    private static ArrayList<Rect> subtract(ArrayList<Rect> a, ArrayList<Rect> b) {
        ArrayList<Rect> left = copy(a);
        for (int j = 0; j < b.size(); j++) {
            Rect cut = b.get(j);
            ArrayList<Rect> next = new ArrayList<Rect>();
            for (int i = 0; i < left.size(); i++) {
                Rect r = left.get(i);
                if (cut.left >= r.right || cut.right <= r.left || cut.top >= r.bottom
                        || cut.bottom <= r.top) {
                    next.add(r);
                    continue;
                }
                if (cut.top > r.top) {
                    next.add(new Rect(r.left, r.top, r.right, cut.top));
                }
                if (cut.bottom < r.bottom) {
                    next.add(new Rect(r.left, cut.bottom, r.right, r.bottom));
                }
                int t = Math.max(r.top, cut.top);
                int bo = Math.min(r.bottom, cut.bottom);
                if (cut.left > r.left) {
                    next.add(new Rect(r.left, t, cut.left, bo));
                }
                if (cut.right < r.right) {
                    next.add(new Rect(cut.right, t, r.right, bo));
                }
            }
            left = next;
        }
        return left;
    }

    @Override
    public boolean equals(Object obj) {
        if (!(obj instanceof Region)) {
            return false;
        }
        Region other = (Region) obj;
        return subtract(rects, other.rects).isEmpty() && subtract(other.rects, rects).isEmpty();
    }

    @Override
    public String toString() {
        return "SkRegion(" + rects + ")";
    }
}
