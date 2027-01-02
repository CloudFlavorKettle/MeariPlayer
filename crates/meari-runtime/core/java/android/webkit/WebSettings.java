/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.webkit;

import dev.meari.android.Host;

/**
 * 웹 화면의 설정. 메아리의 웹 화면은 글 위주의 문서만 보여 주므로, 글자 크기 말고는 값을
 * 기억만 하고 쓰지 않는다.
 */
public class WebSettings {
    /** 웹 서버에 알리는 브라우저 이름. 메아리의 웹 화면은 인터넷에 나가지 않는다. */
    public static String getDefaultUserAgent(android.content.Context context) {
        return "Meari/0.1 (Android 6.0; no JavaScript)";
    }

    public static final int LOAD_DEFAULT = -1;
    public static final int LOAD_NORMAL = 0;
    public static final int LOAD_CACHE_ELSE_NETWORK = 1;
    public static final int LOAD_NO_CACHE = 2;
    public static final int LOAD_CACHE_ONLY = 3;
    public static final int MIXED_CONTENT_ALWAYS_ALLOW = 0;
    public static final int MIXED_CONTENT_NEVER_ALLOW = 1;
    public static final int MIXED_CONTENT_COMPATIBILITY_MODE = 2;

    public enum LayoutAlgorithm {
        NORMAL,
        SINGLE_COLUMN,
        NARROW_COLUMNS,
        TEXT_AUTOSIZING
    }

    public enum PluginState {
        ON,
        ON_DEMAND,
        OFF
    }

    public enum RenderPriority {
        NORMAL,
        HIGH,
        LOW
    }

    public enum ZoomDensity {
        FAR,
        MEDIUM,
        CLOSE
    }

    private final WebView owner;
    private boolean javaScript;
    private boolean zoom = true;
    private boolean builtInZoom;
    private boolean displayZoom = true;
    private boolean domStorage;
    private boolean database;
    private boolean fileAccess = true;
    private boolean wideViewPort;
    private boolean overview;
    private boolean images = true;
    private int cacheMode = LOAD_DEFAULT;
    private int textZoom = 100;
    private int fontSize = 16;
    private String userAgent = "Mozilla/5.0 (Linux; Android 6.0; Meari) AppleWebKit/537.36";
    private String encoding = "UTF-8";
    private LayoutAlgorithm layout = LayoutAlgorithm.NORMAL;

    WebSettings(WebView owner) {
        this.owner = owner;
    }

    /** 글자 크기에 곱할 값. */
    float textScale() {
        return textZoom / 100f * fontSize / 16f;
    }

    public void setJavaScriptEnabled(boolean flag) {
        if (flag) {
            Host.notice("WebSettings.setJavaScriptEnabled (메아리의 웹 화면은 스크립트를 돌리지 않음)");
        }
        javaScript = flag;
    }

    public boolean getJavaScriptEnabled() {
        return javaScript;
    }

    public void setTextZoom(int textZoom) {
        this.textZoom = Math.max(1, textZoom);
        owner.restyle();
    }

    public int getTextZoom() {
        return textZoom;
    }

    public void setDefaultFontSize(int size) {
        fontSize = Math.max(1, Math.min(72, size));
        owner.restyle();
    }

    public int getDefaultFontSize() {
        return fontSize;
    }

    public void setDefaultFixedFontSize(int size) {
    }

    public void setMinimumFontSize(int size) {
    }

    public void setSupportZoom(boolean support) {
        zoom = support;
    }

    public boolean supportZoom() {
        return zoom;
    }

    public void setBuiltInZoomControls(boolean enabled) {
        builtInZoom = enabled;
    }

    public boolean getBuiltInZoomControls() {
        return builtInZoom;
    }

    public void setDisplayZoomControls(boolean enabled) {
        displayZoom = enabled;
    }

    public boolean getDisplayZoomControls() {
        return displayZoom;
    }

    public void setDomStorageEnabled(boolean flag) {
        domStorage = flag;
    }

    public boolean getDomStorageEnabled() {
        return domStorage;
    }

    public void setDatabaseEnabled(boolean flag) {
        database = flag;
    }

    public boolean getDatabaseEnabled() {
        return database;
    }

    public void setAllowFileAccess(boolean allow) {
        fileAccess = allow;
    }

    public boolean getAllowFileAccess() {
        return fileAccess;
    }

    public void setAllowContentAccess(boolean allow) {
    }

    public void setAllowFileAccessFromFileURLs(boolean flag) {
    }

    public void setAllowUniversalAccessFromFileURLs(boolean flag) {
    }

    public void setUseWideViewPort(boolean use) {
        wideViewPort = use;
    }

    public boolean getUseWideViewPort() {
        return wideViewPort;
    }

    public void setLoadWithOverviewMode(boolean overview) {
        this.overview = overview;
    }

    public boolean getLoadWithOverviewMode() {
        return overview;
    }

    public void setLoadsImagesAutomatically(boolean flag) {
        images = flag;
    }

    public boolean getLoadsImagesAutomatically() {
        return images;
    }

    public void setBlockNetworkImage(boolean flag) {
    }

    public void setBlockNetworkLoads(boolean flag) {
    }

    public void setCacheMode(int mode) {
        cacheMode = mode;
    }

    public int getCacheMode() {
        return cacheMode;
    }

    public void setAppCacheEnabled(boolean flag) {
    }

    public void setAppCacheMaxSize(long appCacheMaxSize) {
    }

    public void setAppCachePath(String path) {
    }

    public void setGeolocationEnabled(boolean flag) {
    }

    public void setSaveFormData(boolean save) {
    }

    public void setSavePassword(boolean save) {
    }

    public void setSupportMultipleWindows(boolean support) {
    }

    public void setJavaScriptCanOpenWindowsAutomatically(boolean flag) {
    }

    public void setMediaPlaybackRequiresUserGesture(boolean require) {
    }

    public void setMixedContentMode(int mode) {
    }

    public void setPluginState(PluginState state) {
    }

    public void setRenderPriority(RenderPriority priority) {
    }

    public void setDefaultZoom(ZoomDensity zoom) {
    }

    public void setLayoutAlgorithm(LayoutAlgorithm algorithm) {
        layout = algorithm;
    }

    public LayoutAlgorithm getLayoutAlgorithm() {
        return layout;
    }

    public void setUserAgentString(String ua) {
        if (ua != null) {
            userAgent = ua;
        }
    }

    public String getUserAgentString() {
        return userAgent;
    }

    public void setDefaultTextEncodingName(String encoding) {
        this.encoding = encoding;
    }

    public String getDefaultTextEncodingName() {
        return encoding;
    }

    public void setStandardFontFamily(String font) {
    }

    public void setSansSerifFontFamily(String font) {
    }

    public void setSerifFontFamily(String font) {
    }

    public void setFixedFontFamily(String font) {
    }

    public void setDatabasePath(String path) {
    }

    public void setGeolocationDatabasePath(String path) {
    }

    public void setSafeBrowsingEnabled(boolean enabled) {
    }
}
