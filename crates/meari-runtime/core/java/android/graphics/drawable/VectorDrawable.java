/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명과 SVG의 경로 문법 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable;

import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.Rect;
import java.util.ArrayList;

/**
 * 선과 굽은 선으로 적힌 그림 (XML의 vector). 크기가 바뀌어도 매끄럽다.
 * 경로마다 칠할 색·테두리 색과 두께가 있다. 움직임(animated vector), 잘라 내기(clip-path),
 * 색의 흐름은 없다.
 */
public class VectorDrawable extends Drawable {
    private final int width;
    private final int height;
    private final float viewportWidth;
    private final float viewportHeight;
    private final ArrayList<Shape> shapes = new ArrayList<Shape>();
    private int alpha = 255;

    /** 경로 하나: 그림 안의 좌표로 적은 명령들과 색. */
    private static final class Shape {
        /** 명령: 0 옮기기(x, y), 1 선(x, y), 2 굽은 선(x1, y1, x2, y2, x, y), 3 닫기. */
        byte[] kinds;
        float[] points;
        int fill;
        int stroke;
        float strokeWidth;
        boolean evenOdd;
    }

    public VectorDrawable(int width, int height, float viewportWidth, float viewportHeight) {
        this.width = width;
        this.height = height;
        this.viewportWidth = viewportWidth > 0 ? viewportWidth : Math.max(width, 1);
        this.viewportHeight = viewportHeight > 0 ? viewportHeight : Math.max(height, 1);
    }

    /**
     * 경로를 더한다. data는 SVG의 경로 문법이고, matrix는 이 경로가 든 묶음(group)들의
     * 옮기기·늘이기·돌리기를 합친 것 (a, b, c, d, e, f: x' = a·x + c·y + e, y' = b·x + d·y + f).
     * 알아들을 수 없는 경로는 알아들은 데까지만 그린다.
     */
    public void addPath(String data, int fill, int stroke, float strokeWidth, boolean evenOdd,
            float[] matrix) {
        Parser parser = new Parser(data, matrix);
        parser.run();
        Shape shape = new Shape();
        shape.kinds = parser.kinds();
        shape.points = parser.points();
        shape.fill = fill;
        shape.stroke = stroke;
        float scale = (float) Math.sqrt(Math.abs(matrix[0] * matrix[3] - matrix[1] * matrix[2]));
        shape.strokeWidth = strokeWidth * scale;
        shape.evenOdd = evenOdd;
        shapes.add(shape);
    }

    @Override
    public int getIntrinsicWidth() {
        return width;
    }

    @Override
    public int getIntrinsicHeight() {
        return height;
    }

    @Override
    public void setAlpha(int alpha) {
        this.alpha = alpha;
    }

    @Override
    public int getAlpha() {
        return alpha;
    }

    @Override
    public void draw(Canvas canvas) {
        Rect bounds = getBounds();
        float scaleX = bounds.width() / viewportWidth;
        float scaleY = bounds.height() / viewportHeight;
        Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        for (int i = 0; i < shapes.size(); i++) {
            Shape shape = shapes.get(i);
            Path path = new Path();
            if (shape.evenOdd) {
                path.setFillType(Path.FillType.EVEN_ODD);
            }
            int at = 0;
            float[] p = shape.points;
            for (int k = 0; k < shape.kinds.length; k++) {
                switch (shape.kinds[k]) {
                    case 0:
                        path.moveTo(bounds.left + p[at] * scaleX, bounds.top + p[at + 1] * scaleY);
                        at += 2;
                        break;
                    case 1:
                        path.lineTo(bounds.left + p[at] * scaleX, bounds.top + p[at + 1] * scaleY);
                        at += 2;
                        break;
                    case 2:
                        path.cubicTo(bounds.left + p[at] * scaleX, bounds.top + p[at + 1] * scaleY,
                                bounds.left + p[at + 2] * scaleX, bounds.top + p[at + 3] * scaleY,
                                bounds.left + p[at + 4] * scaleX, bounds.top + p[at + 5] * scaleY);
                        at += 6;
                        break;
                    default:
                        path.close();
                        break;
                }
            }
            if ((shape.fill >>> 24) != 0) {
                paint.setStyle(Paint.Style.FILL);
                paint.setColor(shape.fill);
                paint.setAlpha((shape.fill >>> 24) * alpha / 255);
                canvas.drawPath(path, paint);
            }
            if ((shape.stroke >>> 24) != 0 && shape.strokeWidth > 0) {
                paint.setStyle(Paint.Style.STROKE);
                paint.setStrokeWidth(shape.strokeWidth * Math.min(scaleX, scaleY));
                paint.setColor(shape.stroke);
                paint.setAlpha((shape.stroke >>> 24) * alpha / 255);
                canvas.drawPath(path, paint);
            }
        }
    }

    /** 경로 문법을 읽어 옮기기·선·굽은 선·닫기로 바꾼다. */
    private static final class Parser {
        private final String text;
        private final float[] matrix;
        private int at;
        private final ArrayList<Byte> kinds = new ArrayList<Byte>();
        private final ArrayList<Float> points = new ArrayList<Float>();
        // 지금 자리, 이 조각이 시작한 자리, 바로 앞 굽은 선의 조절점.
        private float x;
        private float y;
        private float startX;
        private float startY;
        private float controlX;
        private float controlY;
        private char last;

        Parser(String text, float[] matrix) {
            this.text = text == null ? "" : text;
            this.matrix = matrix;
        }

        byte[] kinds() {
            byte[] out = new byte[kinds.size()];
            for (int i = 0; i < out.length; i++) {
                out[i] = kinds.get(i);
            }
            return out;
        }

        float[] points() {
            float[] out = new float[points.size()];
            for (int i = 0; i < out.length; i++) {
                out[i] = points.get(i);
            }
            return out;
        }

        private void point(float px, float py) {
            points.add(matrix[0] * px + matrix[2] * py + matrix[4]);
            points.add(matrix[1] * px + matrix[3] * py + matrix[5]);
        }

        private void move(float px, float py) {
            kinds.add((byte) 0);
            point(px, py);
            x = px;
            y = py;
            startX = px;
            startY = py;
        }

        private void line(float px, float py) {
            kinds.add((byte) 1);
            point(px, py);
            x = px;
            y = py;
        }

        private void cubic(float x1, float y1, float x2, float y2, float px, float py) {
            kinds.add((byte) 2);
            point(x1, y1);
            point(x2, y2);
            point(px, py);
            controlX = x2;
            controlY = y2;
            x = px;
            y = py;
        }

        private void skip() {
            while (at < text.length()) {
                char c = text.charAt(at);
                if (c == ' ' || c == ',' || c == '\n' || c == '\t' || c == '\r') {
                    at++;
                } else {
                    break;
                }
            }
        }

        private boolean numberAhead() {
            skip();
            if (at >= text.length()) {
                return false;
            }
            char c = text.charAt(at);
            return (c >= '0' && c <= '9') || c == '-' || c == '+' || c == '.';
        }

        /** 숫자 하나. 숫자가 없으면 NaN. */
        private float number() {
            skip();
            int from = at;
            if (at < text.length() && (text.charAt(at) == '-' || text.charAt(at) == '+')) {
                at++;
            }
            boolean dot = false;
            while (at < text.length()) {
                char c = text.charAt(at);
                if (c >= '0' && c <= '9') {
                    at++;
                } else if (c == '.' && !dot) {
                    dot = true;
                    at++;
                } else if ((c == 'e' || c == 'E') && at > from) {
                    at++;
                    if (at < text.length() && (text.charAt(at) == '-' || text.charAt(at) == '+')) {
                        at++;
                    }
                } else {
                    break;
                }
            }
            if (at == from) {
                return Float.NaN;
            }
            try {
                return Float.parseFloat(text.substring(from, at));
            } catch (NumberFormatException e) {
                return Float.NaN;
            }
        }

        /** 둥근 선의 깃발(0이나 1). 다음 숫자와 붙여 쓸 수 있다. */
        private boolean flag() {
            skip();
            if (at < text.length() && (text.charAt(at) == '0' || text.charAt(at) == '1')) {
                return text.charAt(at++) == '1';
            }
            return false;
        }

        void run() {
            char command = 0;
            while (true) {
                skip();
                if (at >= text.length()) {
                    return;
                }
                char c = text.charAt(at);
                if ((c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z')) {
                    command = c;
                    at++;
                } else if (command == 0 || !numberAhead()) {
                    return;
                } else if (command == 'M') {
                    // 옮기기 뒤에 이어지는 숫자들은 선이다.
                    command = 'L';
                } else if (command == 'm') {
                    command = 'l';
                }
                if (!step(command)) {
                    return;
                }
                last = command;
                if (command == 'Z' || command == 'z') {
                    command = 0;
                }
            }
        }

        private boolean step(char command) {
            boolean relative = command >= 'a';
            float baseX = relative ? x : 0;
            float baseY = relative ? y : 0;
            char kind = Character.toUpperCase(command);
            boolean smooth = last == 'C' || last == 'c' || last == 'S' || last == 's';
            boolean smoothQuad = last == 'Q' || last == 'q' || last == 'T' || last == 't';
            switch (kind) {
                case 'M': {
                    float px = number();
                    float py = number();
                    if (py != py) {
                        return false;
                    }
                    move(baseX + px, baseY + py);
                    return true;
                }
                case 'L': {
                    float px = number();
                    float py = number();
                    if (py != py) {
                        return false;
                    }
                    line(baseX + px, baseY + py);
                    return true;
                }
                case 'H': {
                    float px = number();
                    if (px != px) {
                        return false;
                    }
                    line(baseX + px, y);
                    return true;
                }
                case 'V': {
                    float py = number();
                    if (py != py) {
                        return false;
                    }
                    line(x, baseY + py);
                    return true;
                }
                case 'C': {
                    float x1 = number();
                    float y1 = number();
                    float x2 = number();
                    float y2 = number();
                    float px = number();
                    float py = number();
                    if (py != py) {
                        return false;
                    }
                    cubic(baseX + x1, baseY + y1, baseX + x2, baseY + y2, baseX + px, baseY + py);
                    return true;
                }
                case 'S': {
                    float x2 = number();
                    float y2 = number();
                    float px = number();
                    float py = number();
                    if (py != py) {
                        return false;
                    }
                    // 첫 조절점은 앞 굽은 선의 둘째 조절점을 지금 자리에 대해 뒤집은 것.
                    float x1 = smooth ? 2 * x - controlX : x;
                    float y1 = smooth ? 2 * y - controlY : y;
                    cubic(x1, y1, baseX + x2, baseY + y2, baseX + px, baseY + py);
                    return true;
                }
                case 'Q': {
                    float qx = number();
                    float qy = number();
                    float px = number();
                    float py = number();
                    if (py != py) {
                        return false;
                    }
                    quad(baseX + qx, baseY + qy, baseX + px, baseY + py);
                    return true;
                }
                case 'T': {
                    float px = number();
                    float py = number();
                    if (py != py) {
                        return false;
                    }
                    float qx = smoothQuad ? 2 * x - controlX : x;
                    float qy = smoothQuad ? 2 * y - controlY : y;
                    quad(qx, qy, baseX + px, baseY + py);
                    return true;
                }
                case 'A': {
                    float rx = number();
                    float ry = number();
                    float turn = number();
                    if (turn != turn) {
                        return false;
                    }
                    boolean large = flag();
                    boolean sweep = flag();
                    float px = number();
                    float py = number();
                    if (py != py) {
                        return false;
                    }
                    arc(rx, ry, turn, large, sweep, baseX + px, baseY + py);
                    return true;
                }
                case 'Z':
                    kinds.add((byte) 3);
                    x = startX;
                    y = startY;
                    return true;
                default:
                    return false;
            }
        }

        /** 조절점이 하나인 굽은 선을 둘인 것으로 바꿔 적는다. */
        private void quad(float qx, float qy, float px, float py) {
            float x1 = x + (qx - x) * 2 / 3;
            float y1 = y + (qy - y) * 2 / 3;
            float x2 = px + (qx - px) * 2 / 3;
            float y2 = py + (qy - py) * 2 / 3;
            cubic(x1, y1, x2, y2, px, py);
            controlX = qx;
            controlY = qy;
        }

        /** 타원의 한 부분을 굽은 선 몇 개로 바꿔 적는다 (SVG 명세의 "끝점에서 중심으로"). */
        private void arc(float rx, float ry, float degrees, boolean large, boolean sweep,
                float px, float py) {
            if (x == px && y == py) {
                return;
            }
            rx = Math.abs(rx);
            ry = Math.abs(ry);
            if (rx == 0 || ry == 0) {
                line(px, py);
                return;
            }
            double phi = Math.toRadians(degrees);
            double cos = Math.cos(phi);
            double sin = Math.sin(phi);
            double dx = (x - px) / 2.0;
            double dy = (y - py) / 2.0;
            double x1 = cos * dx + sin * dy;
            double y1 = -sin * dx + cos * dy;
            double lambda = x1 * x1 / (rx * rx) + y1 * y1 / (ry * ry);
            double a = rx;
            double b = ry;
            if (lambda > 1) {
                double grow = Math.sqrt(lambda);
                a *= grow;
                b *= grow;
            }
            double top = a * a * b * b - a * a * y1 * y1 - b * b * x1 * x1;
            double bottom = a * a * y1 * y1 + b * b * x1 * x1;
            double factor = bottom == 0 ? 0 : Math.sqrt(Math.max(0, top / bottom));
            if (large == sweep) {
                factor = -factor;
            }
            double cx1 = factor * a * y1 / b;
            double cy1 = -factor * b * x1 / a;
            double cx = cos * cx1 - sin * cy1 + (x + px) / 2.0;
            double cy = sin * cx1 + cos * cy1 + (y + py) / 2.0;
            double start = Math.atan2((y1 - cy1) / b, (x1 - cx1) / a);
            double end = Math.atan2((-y1 - cy1) / b, (-x1 - cx1) / a);
            double sweepAngle = end - start;
            if (sweep && sweepAngle < 0) {
                sweepAngle += 2 * Math.PI;
            } else if (!sweep && sweepAngle > 0) {
                sweepAngle -= 2 * Math.PI;
            }
            int pieces = (int) Math.ceil(Math.abs(sweepAngle) / (Math.PI / 2) - 1e-9);
            if (pieces < 1) {
                pieces = 1;
            }
            double each = sweepAngle / pieces;
            double handle = 4.0 / 3.0 * Math.tan(each / 4);
            double angle = start;
            for (int i = 0; i < pieces; i++) {
                double next = angle + each;
                double c0 = Math.cos(angle);
                double s0 = Math.sin(angle);
                double c1 = Math.cos(next);
                double s1 = Math.sin(next);
                double ax = c0 - handle * s0;
                double ay = s0 + handle * c0;
                double bx = c1 + handle * s1;
                double by = s1 - handle * c1;
                float endX = i == pieces - 1 ? px : (float) (cx + cos * a * c1 - sin * b * s1);
                float endY = i == pieces - 1 ? py : (float) (cy + sin * a * c1 + cos * b * s1);
                cubic((float) (cx + cos * a * ax - sin * b * ay),
                        (float) (cy + sin * a * ax + cos * b * ay),
                        (float) (cx + cos * a * bx - sin * b * by),
                        (float) (cy + sin * a * bx + cos * b * by),
                        endX, endY);
                angle = next;
            }
        }
    }
}
