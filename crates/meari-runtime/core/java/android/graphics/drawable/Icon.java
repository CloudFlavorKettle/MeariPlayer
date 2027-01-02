/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable;

import android.content.Context;
import android.graphics.Bitmap;

/** 알림 등에 붙이는 작은 그림의 이름표. 메아리는 알림에 앱의 그림을 쓰므로 기억만 한다. */
public final class Icon {
    public static final int TYPE_BITMAP = 1;
    public static final int TYPE_RESOURCE = 2;

    private int resId;
    private Bitmap bitmap;

    private Icon() {
    }

    public static Icon createWithResource(Context context, int resId) {
        Icon icon = new Icon();
        icon.resId = resId;
        return icon;
    }

    public static Icon createWithResource(String resPackage, int resId) {
        return createWithResource((Context) null, resId);
    }

    public static Icon createWithBitmap(Bitmap bits) {
        Icon icon = new Icon();
        icon.bitmap = bits;
        return icon;
    }

    public static Icon createWithAdaptiveBitmap(Bitmap bits) {
        return createWithBitmap(bits);
    }

    public int getType() {
        return bitmap != null ? TYPE_BITMAP : TYPE_RESOURCE;
    }

    public int getResId() {
        return resId;
    }

    public Icon setTint(int tint) {
        return this;
    }

    public Drawable loadDrawable(Context context) {
        if (bitmap != null) {
            return new BitmapDrawable(bitmap);
        }
        return context != null && resId != 0 ? context.getResources().getDrawable(resId) : null;
    }
}
