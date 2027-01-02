/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/**
 * 경로의 길이를 재고, 길을 따라 얼마쯤 간 곳의 자리와 방향을 알려 준다. 굽은 선은 곧은 선들로
 * 펴서 재므로 길이는 어림값이다. 경로에 선이 여럿이면 하나씩 본다 (nextContour).
 */
public class PathMeasure {
    public static final int POSITION_MATRIX_FLAG = 1;
    public static final int TANGENT_MATRIX_FLAG = 2;

    /** 선마다: 점들 [x, y, …]. */
    private float[][] contours = new float[0][];
    private boolean[] closed = new boolean[0];
    private int current;
    private boolean forceClosed;

    public PathMeasure() {
    }

    public PathMeasure(Path path, boolean forceClosed) {
        setPath(path, forceClosed);
    }

    public void setPath(Path path, boolean forceClosed) {
        this.forceClosed = forceClosed;
        current = 0;
        if (path == null) {
            contours = new float[0][];
            closed = new boolean[0];
            return;
        }
        float[] flat = path.nFlatten();
        java.util.ArrayList<float[]> found = new java.util.ArrayList<float[]>();
        java.util.ArrayList<Boolean> ends = new java.util.ArrayList<Boolean>();
        int at = 0;
        while (at + 1 < flat.length) {
            int points = (int) flat[at];
            boolean isClosed = flat[at + 1] != 0f || forceClosed;
            at += 2;
            int extra = isClosed && points > 1 ? 1 : 0;
            float[] line = new float[(points + extra) * 2];
            System.arraycopy(flat, at, line, 0, points * 2);
            if (extra == 1) {
                line[points * 2] = line[0];
                line[points * 2 + 1] = line[1];
            }
            at += points * 2;
            if (points > 1) {
                found.add(line);
                ends.add(Boolean.valueOf(isClosed));
            }
        }
        contours = found.toArray(new float[found.size()][]);
        closed = new boolean[contours.length];
        for (int i = 0; i < closed.length; i++) {
            closed[i] = ends.get(i).booleanValue();
        }
    }

    private float[] line() {
        return current < contours.length ? contours[current] : null;
    }

    public float getLength() {
        float[] line = line();
        if (line == null) {
            return 0f;
        }
        float total = 0f;
        for (int i = 2; i + 1 < line.length; i += 2) {
            total += (float) Math.hypot(line[i] - line[i - 2], line[i + 1] - line[i - 1]);
        }
        return total;
    }

    public boolean getPosTan(float distance, float[] pos, float[] tan) {
        float[] line = line();
        if (line == null) {
            return false;
        }
        float left = Math.max(0f, distance);
        for (int i = 2; i + 1 < line.length; i += 2) {
            float dx = line[i] - line[i - 2];
            float dy = line[i + 1] - line[i - 1];
            float length = (float) Math.hypot(dx, dy);
            boolean last = i + 3 >= line.length;
            if (left <= length || last) {
                float t = length == 0f ? 0f : Math.min(1f, left / length);
                if (pos != null) {
                    pos[0] = line[i - 2] + dx * t;
                    pos[1] = line[i - 1] + dy * t;
                }
                if (tan != null) {
                    tan[0] = length == 0f ? 1f : dx / length;
                    tan[1] = length == 0f ? 0f : dy / length;
                }
                return true;
            }
            left -= length;
        }
        return false;
    }

    public boolean getMatrix(float distance, Matrix matrix, int flags) {
        float[] pos = new float[2];
        float[] tan = new float[2];
        if (!getPosTan(distance, pos, tan)) {
            return false;
        }
        matrix.reset();
        if ((flags & TANGENT_MATRIX_FLAG) != 0) {
            matrix.postRotate((float) Math.toDegrees(Math.atan2(tan[1], tan[0])));
        }
        if ((flags & POSITION_MATRIX_FLAG) != 0) {
            matrix.postTranslate(pos[0], pos[1]);
        }
        return true;
    }

    /** 길의 한 토막(startD부터 stopD까지)을 dst에 더한다. */
    public boolean getSegment(float startD, float stopD, Path dst, boolean startWithMoveTo) {
        float[] line = line();
        float total = getLength();
        startD = Math.max(0f, startD);
        stopD = Math.min(total, stopD);
        if (line == null || startD > stopD) {
            return false;
        }
        float[] pos = new float[2];
        getPosTan(startD, pos, null);
        if (startWithMoveTo) {
            dst.moveTo(pos[0], pos[1]);
        } else {
            dst.lineTo(pos[0], pos[1]);
        }
        float walked = 0f;
        for (int i = 2; i + 1 < line.length; i += 2) {
            walked += (float) Math.hypot(line[i] - line[i - 2], line[i + 1] - line[i - 1]);
            if (walked > startD && walked < stopD) {
                dst.lineTo(line[i], line[i + 1]);
            }
        }
        getPosTan(stopD, pos, null);
        dst.lineTo(pos[0], pos[1]);
        return true;
    }

    public boolean isClosed() {
        return current < closed.length && closed[current];
    }

    public boolean nextContour() {
        if (current + 1 < contours.length) {
            current++;
            return true;
        }
        current = contours.length;
        return false;
    }
}
