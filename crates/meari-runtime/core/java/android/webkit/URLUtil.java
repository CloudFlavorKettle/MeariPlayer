/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.webkit;

/** 주소를 살펴보는 작은 도구들. */
public final class URLUtil {
    private static boolean starts(String url, String prefix) {
        return url != null && url.length() >= prefix.length()
                && url.substring(0, prefix.length()).equalsIgnoreCase(prefix);
    }

    public static boolean isAssetUrl(String url) {
        return starts(url, "file:///android_asset/");
    }

    public static boolean isFileUrl(String url) {
        return starts(url, "file://") && !isAssetUrl(url);
    }

    public static boolean isAboutUrl(String url) {
        return starts(url, "about:");
    }

    public static boolean isDataUrl(String url) {
        return starts(url, "data:");
    }

    public static boolean isJavaScriptUrl(String url) {
        return starts(url, "javascript:");
    }

    public static boolean isHttpUrl(String url) {
        return starts(url, "http://");
    }

    public static boolean isHttpsUrl(String url) {
        return starts(url, "https://");
    }

    public static boolean isNetworkUrl(String url) {
        return isHttpUrl(url) || isHttpsUrl(url);
    }

    public static boolean isContentUrl(String url) {
        return starts(url, "content:");
    }

    public static boolean isValidUrl(String url) {
        if (url == null || url.length() == 0) {
            return false;
        }
        return isAssetUrl(url) || isFileUrl(url) || isAboutUrl(url) || isNetworkUrl(url)
                || isJavaScriptUrl(url) || isContentUrl(url) || isDataUrl(url);
    }
}
