/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

public class ViewGroupOverlay extends ViewOverlay {
    ViewGroupOverlay() {
    }

    public void add(View view) {
        dev.meari.android.Host.notice("ViewGroupOverlay.add (덧그리는 층은 그리지 않음)");
    }

    public void remove(View view) {
    }
}
