/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.res;

import android.graphics.drawable.Drawable;
import android.os.Bundle;
import android.util.AttributeSet;
import android.util.TypedValue;
import java.io.InputStream;

/** 런타임이 Rust로 구현한 Resources에 덧붙이는 메서드들 (`Runtime::graft`). */
public final class ResourcesMore {
    private ResourcesMore() {
    }

    // 테마를 함께 넘기는 꼴: 메아리는 색과 그림을 테마와 상관없이 읽는다.
    public static ColorStateList getColorStateList(Resources r, int id, Resources.Theme theme) { return r.getColorStateList(id); }
    public static int getColor(Resources r, int id, Resources.Theme theme) { return r.getColor(id); }
    // 화면 밀도를 골라 달라는 꼴: 메아리는 그림을 기준 밀도로 읽는다.
    public static Drawable getDrawableForDensity(Resources r, int id, int density) { return r.getDrawable(id); }
    public static Drawable getDrawableForDensity(Resources r, int id, int density, Resources.Theme theme) { return r.getDrawable(id); }
    public static void getValueForDensity(Resources r, int id, int density, TypedValue outValue, boolean resolveRefs) {
        r.getValue(id, outValue, resolveRefs);
    }
    public static void getValue(Resources r, String name, TypedValue outValue, boolean resolveRefs) {
        int id = r.getIdentifier(name, "string", null);
        if (id == 0) {
            throw new Resources.NotFoundException("String resource name " + name);
        }
        r.getValue(id, outValue, resolveRefs);
    }
    public static CharSequence getText(Resources r, int id, CharSequence def) {
        try {
            return r.getText(id);
        } catch (Resources.NotFoundException e) {
            return def;
        }
    }
    public static CharSequence getQuantityText(Resources r, int id, int quantity) { return r.getQuantityString(id, quantity); }
    public static InputStream openRawResource(Resources r, int id, TypedValue value) { return r.openRawResource(id); }
    /** 몫으로 적힌 리소스: 메아리는 몫을 소수로 담는다 (50%는 0.5). */
    public static float getFraction(Resources r, int id, int base, int pbase) {
        TypedValue value = new TypedValue();
        r.getValue(id, value, true);
        if (value.type == TypedValue.TYPE_FLOAT) {
            return value.getFloat() * base;
        }
        throw new Resources.NotFoundException("Resource ID #0x" + Integer.toHexString(id));
    }
    public static android.graphics.Movie getMovie(Resources r, int id) {
        dev.meari.android.Host.notice("Resources.getMovie (움직이는 그림 없음)");
        return null;
    }
    public static void parseBundleExtras(Resources r, XmlResourceParser parser, Bundle outBundle) { }
    public static void parseBundleExtra(Resources r, String tagName, AttributeSet attrs, Bundle outBundle) { }
    public static void flushLayoutCache(Resources r) { }
    public static void finishPreloading(Resources r) { }
}
