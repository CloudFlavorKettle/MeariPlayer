/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.util.DisplayMetrics;
import dev.meari.android.Host;

/** 화면. 메아리에서는 앱의 창 안쪽이 곧 화면이다. */
public final class Display {
    /** 앱이 직접 만들 수 없다. WindowManager.getDefaultDisplay()로 얻는다. */
    public Display(Object token) {
        if (token != Host.class) {
            throw new IllegalArgumentException("Display는 직접 만들 수 없습니다");
        }
    }

    public int getDisplayId() {
        return 0;
    }

    public int getWidth() {
        return Host.windowWidth();
    }

    public int getHeight() {
        return Host.windowHeight();
    }

    public void getMetrics(DisplayMetrics out) {
        DisplayMetrics fresh = new DisplayMetrics();
        fresh.widthPixels = getWidth();
        fresh.heightPixels = getHeight();
        out.setTo(fresh);
    }

    /** 화면이 돌아간 정도. 창은 돌지 않으므로 항상 0 (Surface.ROTATION_0). */
    public int getRotation() {
        return 0;
    }

    public int getOrientation() {
        return 0;
    }

    /** 화면 전체의 크기: 메아리에서는 앱 창이 화면이다. */
    public void getRealMetrics(DisplayMetrics out) {
        getMetrics(out);
    }

    public void getSize(android.graphics.Point out) {
        out.x = getWidth();
        out.y = getHeight();
    }

    public void getRectSize(android.graphics.Rect out) {
        out.set(0, 0, getWidth(), getHeight());
    }

    public void getRealSize(android.graphics.Point out) {
        out.x = getWidth();
        out.y = getHeight();
    }

    public float getRefreshRate() {
        return 60f;
    }

    public String getName() {
        return "Meari";
    }
}
