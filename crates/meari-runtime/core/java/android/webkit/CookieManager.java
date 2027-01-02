/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.webkit;

/** 쿠키 보관함. 메아리의 웹 화면은 인터넷에 나가지 않아 쿠키가 없다. */
public class CookieManager {
    private static CookieManager instance;
    private boolean accept = true;

    public static synchronized CookieManager getInstance() {
        if (instance == null) {
            instance = new CookieManager();
        }
        return instance;
    }

    public static void setAcceptFileSchemeCookies(boolean accept) {
    }

    public void setAcceptCookie(boolean accept) {
        this.accept = accept;
    }

    public boolean acceptCookie() {
        return accept;
    }

    public void setAcceptThirdPartyCookies(WebView webview, boolean accept) {
    }

    public void setCookie(String url, String value) {
    }

    public String getCookie(String url) {
        return null;
    }

    public boolean hasCookies() {
        return false;
    }

    public void removeAllCookie() {
    }

    public void removeSessionCookie() {
    }

    public void removeAllCookies(ValueCallback<Boolean> callback) {
        if (callback != null) {
            callback.onReceiveValue(Boolean.FALSE);
        }
    }

    public void flush() {
    }
}
