/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.webkit;

/** 내려받을 것을 만났을 때 듣는 것. 메아리는 부르지 않는다. */
public interface DownloadListener {
    void onDownloadStart(String url, String userAgent, String contentDisposition,
            String mimetype, long contentLength);
}
