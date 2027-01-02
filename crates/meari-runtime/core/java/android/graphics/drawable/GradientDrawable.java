/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable;

import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.RectF;

/**
 * 도형(네모, 둥근 네모, 동그라미)을 색이나 색의 흐름으로 칠하고 테두리를 두르는 것.
 * 색의 흐름은 위에서 아래, 왼쪽에서 오른쪽 같은 곧은 방향만 그린다.
 */
public class GradientDrawable extends Drawable {
    public static final int RECTANGLE = 0;
    public static final int OVAL = 1;
    public static final int LINE = 2;
    public static final int RING = 3;
    public static final int LINEAR_GRADIENT = 0;
    public static final int RADIAL_GRADIENT = 1;
    public static final int SWEEP_GRADIENT = 2;

    public enum Orientation {
        TOP_BOTTOM, TR_BL, RIGHT_LEFT, BR_TL, BOTTOM_TOP, BL_TR, LEFT_RIGHT, TL_BR
    }

    private int shape = RECTANGLE;
    private int color;
    private boolean hasColor;
    private int[] colors;
    private Orientation orientation = Orientation.TOP_BOTTOM;
    private float radius;
    private int strokeWidth;
    private int strokeColor;
    private int width = -1;
    private int height = -1;
    private int alpha = 255;

    public GradientDrawable() {
    }

    public GradientDrawable(Orientation orientation, int[] colors) {
        this.orientation = orientation;
        this.colors = colors;
    }

    public void setShape(int shape) {
        this.shape = shape;
        invalidateSelf();
    }

    public int getShape() {
        return shape;
    }

    public void setColor(int argb) {
        color = argb;
        hasColor = true;
        colors = null;
        invalidateSelf();
    }

    public void setColors(int[] colors) {
        this.colors = colors;
        hasColor = false;
        invalidateSelf();
    }

    public void setOrientation(Orientation orientation) {
        this.orientation = orientation;
    }

    public Orientation getOrientation() {
        return orientation;
    }

    public void setCornerRadius(float radius) {
        this.radius = radius < 0 ? 0 : radius;
        invalidateSelf();
    }

    /** 모서리마다 다른 둥글기: 왼쪽 위, 오른쪽 위, 오른쪽 아래, 왼쪽 아래의 (가로, 세로). */
    public void setCornerRadii(float[] radii) {
        this.radii = radii != null && radii.length >= 8 ? radii.clone() : null;
        if (this.radii == null) {
            radius = radii == null || radii.length == 0 ? 0 : radii[0];
        }
        invalidateSelf();
    }

    private float[] radii;

    public void setStroke(int width, int color) {
        strokeWidth = width;
        strokeColor = color;
        invalidateSelf();
    }

    public void setStroke(int width, android.content.res.ColorStateList colorStateList) {
        setStroke(width, colorStateList == null ? 0 : colorStateList.getDefaultColor());
    }

    public void setStroke(int width, android.content.res.ColorStateList colorStateList,
            float dashWidth, float dashGap) {
        setStroke(width, colorStateList);
    }

    public void setStroke(int width, int color, float dashWidth, float dashGap) {
        setStroke(width, color);
    }

    public void setSize(int width, int height) {
        this.width = width;
        this.height = height;
    }

    public void setGradientType(int gradient) {
    }

    public void setGradientRadius(float gradientRadius) {
    }

    public void setGradientCenter(float x, float y) {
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
    public int getIntrinsicWidth() {
        return width;
    }

    @Override
    public int getIntrinsicHeight() {
        return height;
    }

    /** 모서리마다 둥글기가 다른 네모. 둥글기는 변의 절반을 넘지 않게 줄인다. */
    private android.graphics.Path corners(RectF area) {
        final float k = 0.5523f;
        float[] r = new float[8];
        for (int i = 0; i < 8; i++) {
            float limit = (i % 2 == 0 ? area.width() : area.height()) / 2;
            r[i] = Math.max(0, Math.min(radii[i], limit));
        }
        android.graphics.Path path = new android.graphics.Path();
        path.moveTo(area.left + r[0], area.top);
        path.lineTo(area.right - r[2], area.top);
        path.cubicTo(area.right - r[2] + r[2] * k, area.top, area.right,
                area.top + r[3] - r[3] * k, area.right, area.top + r[3]);
        path.lineTo(area.right, area.bottom - r[5]);
        path.cubicTo(area.right, area.bottom - r[5] + r[5] * k,
                area.right - r[4] + r[4] * k, area.bottom, area.right - r[4], area.bottom);
        path.lineTo(area.left + r[6], area.bottom);
        path.cubicTo(area.left + r[6] - r[6] * k, area.bottom, area.left,
                area.bottom - r[7] + r[7] * k, area.left, area.bottom - r[7]);
        path.lineTo(area.left, area.top + r[1]);
        path.cubicTo(area.left, area.top + r[1] - r[1] * k, area.left + r[0] - r[0] * k,
                area.top, area.left + r[0], area.top);
        path.close();
        return path;
    }

    private void shape(Canvas canvas, RectF area, Paint paint) {
        if (shape == LINE) {
            // 줄: 자리의 한가운데를 가로지르는 테두리 굵기의 선. 칠은 없다.
            if (paint.getStyle() == Paint.Style.STROKE) {
                float middle = (area.top + area.bottom) / 2f;
                canvas.drawLine(area.left, middle, area.right, middle, paint);
            }
            return;
        }
        if (shape != OVAL && radii != null) {
            canvas.drawPath(corners(area), paint);
            return;
        }
        if (shape == OVAL) {
            canvas.drawOval(area, paint);
        } else if (radius > 0) {
            canvas.drawRoundRect(area, radius, radius, paint);
        } else {
            canvas.drawRect(area, paint);
        }
    }

    private static int mix(int from, int to, float at) {
        int result = 0;
        for (int shift = 0; shift <= 24; shift += 8) {
            int a = (from >>> shift) & 0xFF;
            int b = (to >>> shift) & 0xFF;
            result |= (Math.round(a + (b - a) * at) & 0xFF) << shift;
        }
        return result;
    }

    private int colorAt(float at) {
        int last = colors.length - 1;
        float scaled = at * last;
        int index = (int) scaled;
        if (index >= last) {
            return colors[last];
        }
        return mix(colors[index], colors[index + 1], scaled - index);
    }

    @Override
    public void draw(Canvas canvas) {
        android.graphics.Rect bounds = getBounds();
        float inset = strokeWidth / 2f;
        RectF area = new RectF(bounds.left + inset, bounds.top + inset,
                bounds.right - inset, bounds.bottom - inset);
        Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        paint.setStyle(Paint.Style.FILL);
        if (colors != null && colors.length > 1) {
            // 도형 모양으로 잘라 내지는 못한다: 네모난 띠들로 색의 흐름을 칠한다.
            boolean vertical = orientation == Orientation.TOP_BOTTOM
                    || orientation == Orientation.BOTTOM_TOP;
            boolean reversed = orientation == Orientation.BOTTOM_TOP
                    || orientation == Orientation.RIGHT_LEFT
                    || orientation == Orientation.BR_TL || orientation == Orientation.TR_BL;
            int steps = (int) (vertical ? area.height() : area.width());
            paint.setAntiAlias(false);
            for (int step = 0; step < steps; step++) {
                float at = steps <= 1 ? 0 : (float) step / (steps - 1);
                paint.setColor(colorAt(reversed ? 1 - at : at));
                if (vertical) {
                    canvas.drawRect(area.left, area.top + step, area.right, area.top + step + 1, paint);
                } else {
                    canvas.drawRect(area.left + step, area.top, area.left + step + 1, area.bottom, paint);
                }
            }
        } else if (hasColor || colors != null) {
            paint.setColor(colors != null ? colors[0] : color);
            if (alpha < 255) {
                paint.setAlpha(paint.getAlpha() * alpha / 255);
            }
            shape(canvas, area, paint);
        }
        if (strokeWidth > 0) {
            paint.setAntiAlias(true);
            paint.setStyle(Paint.Style.STROKE);
            paint.setStrokeWidth(strokeWidth);
            paint.setColor(strokeColor);
            shape(canvas, area, paint);
        }
    }
}
