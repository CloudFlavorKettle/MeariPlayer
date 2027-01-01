/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.webkit;

import android.net.Uri;
import java.util.Map;

/** 웹 화면이 가져오려는 것 하나. */
public interface WebResourceRequest {
    Uri getUrl();

    boolean isForMainFrame();

    boolean hasGesture();

    String getMethod();

    Map<String, String> getRequestHeaders();
}
