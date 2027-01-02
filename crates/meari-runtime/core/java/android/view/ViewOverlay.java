/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.graphics.drawable.Drawable;

/** 뷰 위에 덧그리는 층. 메아리는 이 층을 그리지 않는다: 넣고 빼는 것을 받기만 한다. */
public class ViewOverlay {
    ViewOverlay() {
    }

    public void add(Drawable drawable) {
        dev.meari.android.Host.notice("ViewOverlay.add (덧그리는 층은 그리지 않음)");
    }

    public void remove(Drawable drawable) {
    }

    public void clear() {
    }
}
