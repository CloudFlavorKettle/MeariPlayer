/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.style;

import android.view.View;

/** 주소가 달린 글. 메아리는 다른 앱(브라우저)을 열지 않는다. */
public class URLSpan extends ClickableSpan {
    private final String url;

    public URLSpan(String url) {
        this.url = url;
    }

    public String getURL() {
        return url;
    }

    @Override
    public void onClick(View widget) {
        dev.meari.android.Host.notice("URLSpan.onClick (다른 앱 열기는 없음: " + url + ")");
    }
}
