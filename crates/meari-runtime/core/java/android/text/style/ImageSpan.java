/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.style;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.drawable.Drawable;

/** 글 사이에 놓는 그림. 메아리는 글 사이에 그림을 그리지 못해서 기억만 한다. */
public class ImageSpan extends CharacterStyle implements UpdateAppearance {
    public static final int ALIGN_BOTTOM = 0;
    public static final int ALIGN_BASELINE = 1;
    public static final int ALIGN_CENTER = 2;

    private Drawable drawable;

    public ImageSpan(Drawable drawable) {
        this.drawable = drawable;
    }

    public ImageSpan(Drawable drawable, int verticalAlignment) {
        this.drawable = drawable;
    }

    public ImageSpan(Context context, Bitmap bitmap) {
    }

    public ImageSpan(Context context, Bitmap bitmap, int verticalAlignment) {
    }

    public ImageSpan(Context context, int resourceId) {
    }

    public ImageSpan(Context context, int resourceId, int verticalAlignment) {
    }

    public Drawable getDrawable() {
        return drawable;
    }

    @Override
    public void updateDrawState(android.text.TextPaint tp) {
    }
}
