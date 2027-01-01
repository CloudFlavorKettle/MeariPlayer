/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.webkit;

import java.io.InputStream;

/** 앱이 웹 화면 대신 내놓는 내용. 메아리의 웹 화면은 묻지 않는다. */
public class WebResourceResponse {
    private String mimeType;
    private String encoding;
    private InputStream data;

    public WebResourceResponse(String mimeType, String encoding, InputStream data) {
        this.mimeType = mimeType;
        this.encoding = encoding;
        this.data = data;
    }

    public String getMimeType() {
        return mimeType;
    }

    public String getEncoding() {
        return encoding;
    }

    public InputStream getData() {
        return data;
    }
}
