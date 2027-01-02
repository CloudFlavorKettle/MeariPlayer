/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.drawable.BitmapDrawable;
import android.graphics.drawable.Drawable;
import android.util.AttributeSet;
import android.view.View;
import dev.meari.android.Host;

/** 그림 하나를 보여 주는 뷰. 그림은 뷰 안에 들어가게 줄이거나 늘여 그린다. */
public class ImageView extends View {
    public enum ScaleType {
        MATRIX, FIT_XY, FIT_START, FIT_CENTER, FIT_END, CENTER, CENTER_CROP, CENTER_INSIDE
    }

    private static final ScaleType[] TYPES = ScaleType.values();

    private Drawable drawable;
    private ScaleType scaleType = ScaleType.FIT_CENTER;
    private int alpha = 255;

    public ImageView(Context context) {
        super(context);
    }

    public ImageView(Context context, AttributeSet attrs) {
        super(context, attrs);
        String type = Host.attr(attrs, "scaleType");
        if (type != null) {
            int index = Integer.parseInt(type);
            if (index >= 0 && index < TYPES.length) {
                scaleType = TYPES[index];
            }
        }
        int source = Host.attrResource(attrs, "src");
        if (source == 0 && attrs != null && attrs.getAttributeValue(
                "http://schemas.android.com/apk/res/android", "src") != null) {
            // 그림을 테마의 값으로 적은 것(`?attr/…`): 테마에서 찾는다.
            android.content.res.TypedArray values =
                    context.obtainStyledAttributes(attrs, new int[] {android.R.attr.src});
            source = values.getResourceId(0, 0);
            values.recycle();
        }
        if (source != 0) {
            // 앱이 재정의한 setImageResource를 거치지 않는다: 앱의 클래스는 아직 만들어지는
            // 중이라 자기 필드를 쓸 수 없다 (폰에서도 생성자는 그림을 바로 단다).
            show(Host.drawable(context, source));
        }
    }

    public ImageView(Context context, AttributeSet attrs, int defStyle) {
        this(context, attrs);
    }

    public void setImageResource(int resource) {
        setImageDrawable(resource == 0 ? null : Host.drawable(getContext(), resource));
    }

    public void setImageBitmap(Bitmap bitmap) {
        setImageDrawable(bitmap == null ? null : new BitmapDrawable(bitmap));
    }

    public void setImageDrawable(Drawable drawable) {
        show(drawable);
    }

    private void show(Drawable drawable) {
        this.drawable = drawable;
        // 크기를 따로 정하지 않으면 그림의 크기가 뷰의 크기다.
        setMinimumWidth(drawable == null ? 0 : Math.max(0, drawable.getIntrinsicWidth())
                + getPaddingLeft() + getPaddingRight());
        setMinimumHeight(drawable == null ? 0 : Math.max(0, drawable.getIntrinsicHeight())
                + getPaddingTop() + getPaddingBottom());
        invalidate();
    }

    public Drawable getDrawable() {
        return drawable;
    }

    public void setScaleType(ScaleType scaleType) {
        this.scaleType = scaleType;
        invalidate();
    }

    // 그림에 거는 변환: 기억만 한다 (그림은 scaleType에 따라 놓인다).
    private android.graphics.Matrix imageMatrix = new android.graphics.Matrix();

    public void setImageMatrix(android.graphics.Matrix matrix) {
        imageMatrix = matrix == null ? new android.graphics.Matrix() : new android.graphics.Matrix(matrix);
        invalidate();
    }

    public android.graphics.Matrix getImageMatrix() {
        return new android.graphics.Matrix(imageMatrix);
    }

    public ScaleType getScaleType() {
        return scaleType;
    }

    public void setImageAlpha(int alpha) {
        this.alpha = alpha;
        invalidate();
    }

    public void setAlpha(int alpha) {
        setImageAlpha(alpha);
    }

    public void setAdjustViewBounds(boolean adjust) {
    }

    public void setMaxWidth(int maxWidth) {
    }

    public void setMaxHeight(int maxHeight) {
    }

    public void setColorFilter(int color) {
        Host.notice("ImageView.setColorFilter");
    }

    public void setColorFilter(int color, android.graphics.PorterDuff.Mode mode) {
        Host.notice("ImageView.setColorFilter");
    }

    /** 그림에 색 입히기: 받기만 한다. */
    public void setImageTintList(android.content.res.ColorStateList tint) {
        Host.notice("ImageView.setImageTintList");
    }

    public void setImageTintMode(android.graphics.PorterDuff.Mode tintMode) {
    }

    public android.content.res.ColorStateList getImageTintList() {
        return null;
    }

    public android.graphics.PorterDuff.Mode getImageTintMode() {
        return null;
    }

    public void clearColorFilter() {
    }

    public void setImageLevel(int level) {
        if (drawable != null) {
            drawable.setLevel(level);
        }
    }

    @Override
    protected void onDraw(Canvas canvas) {
        if (drawable == null) {
            return;
        }
        int left = getPaddingLeft();
        int top = getPaddingTop();
        int width = getWidth() - left - getPaddingRight();
        int height = getHeight() - top - getPaddingBottom();
        int w = drawable.getIntrinsicWidth();
        int h = drawable.getIntrinsicHeight();
        if (w <= 0 || h <= 0 || scaleType == ScaleType.FIT_XY) {
            drawable.setBounds(left, top, left + width, top + height);
        } else {
            float scale;
            if (scaleType == ScaleType.CENTER || scaleType == ScaleType.MATRIX) {
                scale = 1;
            } else if (scaleType == ScaleType.CENTER_CROP) {
                scale = Math.max((float) width / w, (float) height / h);
            } else if (scaleType == ScaleType.CENTER_INSIDE) {
                scale = Math.min(1, Math.min((float) width / w, (float) height / h));
            } else {
                scale = Math.min((float) width / w, (float) height / h);
            }
            int drawnWidth = Math.round(w * scale);
            int drawnHeight = Math.round(h * scale);
            int x = left + (width - drawnWidth) / 2;
            int y = top + (height - drawnHeight) / 2;
            if (scaleType == ScaleType.FIT_START || scaleType == ScaleType.MATRIX) {
                x = left;
                y = top;
            } else if (scaleType == ScaleType.FIT_END) {
                x = left + width - drawnWidth;
                y = top + height - drawnHeight;
            }
            canvas.save();
            canvas.clipRect(left, top, left + width, top + height);
            drawable.setBounds(x, y, x + drawnWidth, y + drawnHeight);
            drawable.setAlpha(alpha);
            drawable.draw(canvas);
            canvas.restore();
            return;
        }
        drawable.setAlpha(alpha);
        drawable.draw(canvas);
    }
}
