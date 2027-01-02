/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.graphics.Rect;
import java.util.ArrayList;
import java.util.List;

/** 화면에서 카메라 등이 파먹은 자리. 메아리의 앱 창에는 그런 곳이 없다. */
public final class DisplayCutout {
    public int getSafeInsetLeft() {
        return 0;
    }

    public int getSafeInsetTop() {
        return 0;
    }

    public int getSafeInsetRight() {
        return 0;
    }

    public int getSafeInsetBottom() {
        return 0;
    }

    public List<Rect> getBoundingRects() {
        return new ArrayList<Rect>();
    }
}
