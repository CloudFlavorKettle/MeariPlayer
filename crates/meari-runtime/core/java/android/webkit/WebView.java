/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.webkit;

import android.app.AlertDialog;
import android.content.Context;
import android.content.DialogInterface;
import android.content.Intent;
import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.net.Uri;
import android.os.Bundle;
import android.os.Handler;
import android.util.AttributeSet;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;
import dev.meari.android.Host;
import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.Map;

/**
 * 웹 화면. 메아리에는 브라우저가 없어서, 이것은 글 위주의 문서를 읽는 뷰다: HTML을 문단들로
 * 풀어(런타임의 html.rs) 문단마다 글자 뷰를 만들어 세로로 쌓고 밀어 본다.
 *
 * 되는 것: 제목·문단·목록·인용·그대로 둔 글(pre)·가로줄·그림(앱 안의 PNG), 링크 누르기,
 * 앱 안의 문서(file:///android_asset/…)와 앱이 준 글(loadData), 지나온 문서로 돌아가기.
 * 안 되는 것: 스크립트, 스타일시트, 표의 칸 맞추기, 입력 양식, 인터넷 주소 열기.
 */
public class WebView extends ScrollView {
    private static final int TEXT = 0xFF202020;
    private static final int LINK = 0xFF1A0DAB;
    private static final int FIELDS = 7;

    /** 열어 본 문서 하나. */
    private static final class Entry {
        String url;
        /** 문서 안의 상대 주소를 풀 때의 기준. */
        String base;
        String content;
        boolean plain;
        int error;
        String errorText;
    }

    private LinearLayout column;
    private final WebSettings settings = new WebSettings(this);
    private WebViewClient client;
    private WebChromeClient chrome;
    private final ArrayList<Entry> history = new ArrayList<Entry>();
    private int at = -1;
    private String title;

    public WebView(Context context) {
        super(context);
        init(context);
    }

    public WebView(Context context, AttributeSet attrs) {
        super(context, attrs);
        init(context);
    }

    public WebView(Context context, AttributeSet attrs, int defStyleAttr) {
        super(context, attrs, defStyleAttr);
        init(context);
    }

    private void init(Context context) {
        column = new LinearLayout(context);
        column.setOrientation(LinearLayout.VERTICAL);
        addView(column, new ViewGroup.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT));
        setBackgroundColor(0xFFFFFFFF);
    }

    public static void setWebContentsDebuggingEnabled(boolean enabled) {
    }

    // ---- 설정과 듣는 것 ----

    public WebSettings getSettings() {
        return settings;
    }

    public void setWebViewClient(WebViewClient client) {
        this.client = client;
    }

    public void setWebChromeClient(WebChromeClient client) {
        this.chrome = client;
    }

    public void setDownloadListener(DownloadListener listener) {
    }

    public void addJavascriptInterface(Object object, String name) {
        Host.notice("WebView.addJavascriptInterface (메아리의 웹 화면은 스크립트를 돌리지 않음)");
    }

    public void removeJavascriptInterface(String name) {
    }

    public void evaluateJavascript(String script, ValueCallback<String> resultCallback) {
        Host.notice("WebView.evaluateJavascript (메아리의 웹 화면은 스크립트를 돌리지 않음)");
        if (resultCallback != null) {
            resultCallback.onReceiveValue("null");
        }
    }

    // ---- 문서 열기 ----

    public void loadUrl(String url, Map<String, String> additionalHttpHeaders) {
        loadUrl(url);
    }

    public void loadUrl(String url) {
        if (url == null) {
            return;
        }
        if (URLUtil.isJavaScriptUrl(url)) {
            Host.notice("WebView.loadUrl(javascript:…) (메아리의 웹 화면은 스크립트를 돌리지 않음)");
            return;
        }
        open(fetch(url));
    }

    public void postUrl(String url, byte[] postData) {
        loadUrl(url);
    }

    public void loadData(String data, String mimeType, String encoding) {
        loadDataWithBaseURL(null, data, mimeType, encoding, null);
    }

    public void loadDataWithBaseURL(String baseUrl, String data, String mimeType,
            String encoding, String historyUrl) {
        Entry entry = new Entry();
        entry.url = historyUrl != null ? historyUrl : "about:blank";
        entry.base = baseUrl;
        entry.plain = mimeType != null && mimeType.toLowerCase().startsWith("text/plain");
        entry.content = data == null ? "" : data;
        if ("base64".equalsIgnoreCase(encoding)) {
            entry.content = utf8(base64(entry.content));
        }
        open(entry);
    }

    /** 주소가 가리키는 문서를 가져온다. 못 가져오면 까닭을 적은 문서가 된다. */
    private Entry fetch(String url) {
        Entry entry = new Entry();
        entry.url = url;
        entry.base = url;
        String lower = url.toLowerCase();
        if (lower.startsWith("about:")) {
            entry.content = "";
        } else if (lower.startsWith("data:")) {
            int comma = url.indexOf(',');
            String head = comma < 0 ? "" : url.substring(5, comma).toLowerCase();
            String body = comma < 0 ? "" : url.substring(comma + 1);
            entry.plain = head.startsWith("text/plain");
            entry.content = head.endsWith(";base64") ? utf8(base64(body)) : unescape(body);
            entry.base = null;
        } else if (URLUtil.isAssetUrl(url)) {
            String path = assetPath(url);
            byte[] bytes = asset(path);
            if (bytes == null) {
                fail(entry, WebViewClient.ERROR_FILE_NOT_FOUND, "net::ERR_FILE_NOT_FOUND",
                        "앱 안에 이 파일이 없습니다.");
            } else if (path.toLowerCase().endsWith(".png")) {
                entry.content = "<img src=\"" + escape(url) + "\">";
            } else {
                entry.plain = path.toLowerCase().endsWith(".txt");
                entry.content = utf8(bytes);
            }
        } else if (URLUtil.isNetworkUrl(url)) {
            Host.notice("WebView: 인터넷 주소 열기 (메아리의 웹 화면은 인터넷에 연결하지 않음)");
            fail(entry, WebViewClient.ERROR_HOST_LOOKUP, "net::ERR_INTERNET_DISCONNECTED",
                    "메아리의 웹 화면은 인터넷에 연결하지 않습니다.");
        } else {
            fail(entry, WebViewClient.ERROR_UNSUPPORTED_SCHEME, "net::ERR_UNKNOWN_URL_SCHEME",
                    "메아리의 웹 화면은 앱 안의 문서만 엽니다.");
        }
        return entry;
    }

    private static void fail(Entry entry, int code, String text, String why) {
        entry.error = code;
        entry.errorText = text;
        entry.content = "<h3>이 페이지를 열 수 없습니다</h3><p>" + why + "</p><p>"
                + escape(entry.url) + "</p>";
    }

    /** 새 문서를 지나온 문서들 끝에 더하고 보여 준다. */
    private void open(Entry entry) {
        while (history.size() > at + 1) {
            history.remove(history.size() - 1);
        }
        history.add(entry);
        at = history.size() - 1;
        show(entry, false);
    }

    private void show(final Entry entry, final boolean reload) {
        build(entry);
        scrollTo(0, 0);
        // 폰에서처럼, 알림은 부른 쪽이 돌아간 뒤에 온다.
        new Handler().post(new Runnable() {
            public void run() {
                if (client != null) {
                    client.onPageStarted(WebView.this, entry.url, null);
                    if (entry.error != 0) {
                        client.onReceivedError(WebView.this, entry.error, entry.errorText,
                                entry.url);
                    }
                    client.doUpdateVisitedHistory(WebView.this, entry.url, reload);
                }
                if (chrome != null) {
                    chrome.onProgressChanged(WebView.this, 100);
                    if (title != null && title.length() > 0) {
                        chrome.onReceivedTitle(WebView.this, title);
                    }
                }
                if (client != null) {
                    client.onPageFinished(WebView.this, entry.url);
                }
            }
        });
    }

    /** 글자 크기 설정이 바뀌었다: 지금 문서를 다시 짓는다. */
    void restyle() {
        if (at >= 0) {
            build(history.get(at));
        }
    }

    // ---- 문서를 뷰들로 ----

    private void build(Entry entry) {
        column.removeAllViews();
        String[] fields = Host.parseHtml(entry.content, entry.plain);
        title = fields[0];
        if (fields[1].length() > 0) {
            setBackgroundColor(Integer.parseInt(fields[1]));
        }
        int text = fields[2].length() > 0 ? Integer.parseInt(fields[2]) : TEXT;
        float scale = settings.textScale();
        for (int i = 3; i + FIELDS <= fields.length; i += FIELDS) {
            View view = block(entry, fields, i, text, scale);
            if (view != null) {
                column.addView(view);
            }
        }
    }

    private View block(final Entry entry, String[] f, int i, int defaultColor, float scale) {
        Context context = getContext();
        String kind = f[i];
        String text = f[i + 1];
        int indent = 8 + 16 * Integer.parseInt(f[i + 4]);
        boolean center = "1".equals(f[i + 5]);
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);

        if (kind.equals("hr")) {
            View line = new View(context);
            line.setBackgroundColor(0xFFBBBBBB);
            params.height = 1;
            params.setMargins(8, 8, 8, 8);
            line.setLayoutParams(params);
            return line;
        }
        if (kind.equals("img")) {
            Bitmap bitmap = image(resolve(entry.base, f[i + 3]));
            if (bitmap != null) {
                ImageView picture = new ImageView(context);
                picture.setImageBitmap(bitmap);
                params.width = ViewGroup.LayoutParams.WRAP_CONTENT;
                params.gravity = center ? Gravity.CENTER_HORIZONTAL : Gravity.LEFT;
                params.setMargins(indent, 4, 8, 4);
                picture.setLayoutParams(params);
                return picture;
            }
            if (text.length() == 0) {
                return null;
            }
            // 그림을 읽지 못하면 그림 대신 적어 둔 글을 보여 준다.
            text = "[" + text + "]";
            kind = "p";
        }

        float size = 16;
        int top = 4;
        if (kind.length() == 2 && kind.charAt(0) == 'h') {
            float[] sizes = {28, 24, 20, 18, 16, 14};
            size = sizes[Math.max(0, Math.min(5, kind.charAt(1) - '1'))];
            top = 12;
        } else if (kind.equals("pre")) {
            size = 14;
        } else if (kind.equals("li")) {
            text = f[i + 3] + text;
        }

        TextView view = new TextView(context);
        view.setText(text);
        view.setTextSize(size * scale);
        view.setPadding(indent, top, 8, 4);
        if (center) {
            view.setGravity(Gravity.CENTER_HORIZONTAL);
        }
        int color = f[i + 6].length() > 0 ? Integer.parseInt(f[i + 6]) : defaultColor;

        if (f[i + 2].length() > 0) {
            String[] links = split(f[i + 2], (char) 2);
            final String[] shown = new String[links.length];
            final String[] targets = new String[links.length];
            for (int n = 0; n < links.length; n++) {
                String[] pair = split(links[n], (char) 1);
                shown[n] = pair[0].length() > 0 ? pair[0] : pair[pair.length - 1];
                targets[n] = pair[pair.length - 1];
            }
            // 덩어리 전체가 링크 하나이면 링크 색으로 보여 준다.
            if (links.length == 1 && f[i + 1].equals(shown[0])) {
                color = LINK;
            }
            view.setOnClickListener(new View.OnClickListener() {
                public void onClick(View v) {
                    choose(shown, targets);
                }
            });
        }
        view.setTextColor(color);
        view.setLayoutParams(params);
        return view;
    }

    /** 덩어리를 눌렀다: 링크가 하나면 바로 가고, 여럿이면 어느 것인지 묻는다. */
    private void choose(String[] shown, final String[] targets) {
        if (targets.length == 1) {
            follow(targets[0]);
            return;
        }
        new AlertDialog.Builder(getContext())
                .setItems(shown, new DialogInterface.OnClickListener() {
                    public void onClick(DialogInterface dialog, int which) {
                        follow(targets[which]);
                    }
                })
                .show();
    }

    private void follow(String href) {
        if (href.length() == 0 || href.charAt(0) == '#') {
            return;
        }
        String url = resolve(at >= 0 ? history.get(at).base : null, href);
        if (client != null && client.shouldOverrideUrlLoading(this, url)) {
            return;
        }
        String lower = url.toLowerCase();
        boolean inside = lower.startsWith("file:") || lower.startsWith("data:")
                || lower.startsWith("about:");
        // 앱이 듣는 것을 달지 않았으면 폰에서도 바깥 주소는 다른 앱(브라우저)이 연다.
        if (!inside && (client == null || !URLUtil.isNetworkUrl(url))) {
            getContext().startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(url)));
            return;
        }
        loadUrl(url);
    }

    private Bitmap image(String url) {
        if (url == null) {
            return null;
        }
        try {
            if (URLUtil.isAssetUrl(url)) {
                byte[] bytes = asset(assetPath(url));
                return bytes == null ? null : BitmapFactory.decodeByteArray(bytes, 0, bytes.length);
            }
            if (url.startsWith("data:image/") && url.indexOf(";base64,") > 0) {
                byte[] bytes = base64(url.substring(url.indexOf(',') + 1));
                return BitmapFactory.decodeByteArray(bytes, 0, bytes.length);
            }
        } catch (RuntimeException e) {
            // 읽지 못하는 그림: 없는 것으로 친다.
        }
        return null;
    }

    // ---- 주소와 글 다루기 ----

    /** 문서 안의 주소를 기준 주소에 맞춰 온전한 주소로. */
    static String resolve(String base, String href) {
        if (href == null) {
            return null;
        }
        href = href.trim();
        int colon = href.indexOf(':');
        if (colon > 0) {
            boolean scheme = true;
            for (int i = 0; i < colon; i++) {
                char c = href.charAt(i);
                if (!(Character.isLetterOrDigit(c) || c == '+' || c == '.' || c == '-')) {
                    scheme = false;
                    break;
                }
            }
            if (scheme) {
                return href;
            }
        }
        if (href.startsWith("//")) {
            return "https:" + href;
        }
        if (base == null) {
            return href;
        }
        String root = base;
        int cut = root.indexOf('#');
        if (cut >= 0) {
            root = root.substring(0, cut);
        }
        if (href.startsWith("#")) {
            return root + href;
        }
        cut = root.indexOf('?');
        if (cut >= 0) {
            root = root.substring(0, cut);
        }
        int slashes = root.indexOf("://");
        int pathStart = slashes < 0 ? 0 : root.indexOf('/', slashes + 3);
        if (pathStart < 0) {
            pathStart = root.length();
            root = root + "/";
        }
        if (href.startsWith("/")) {
            return root.substring(0, pathStart) + href;
        }
        String folder = root.substring(0, root.lastIndexOf('/') + 1);
        // "./"와 "../"를 정리한다.
        while (true) {
            if (href.startsWith("./")) {
                href = href.substring(2);
            } else if (href.startsWith("../")) {
                href = href.substring(3);
                int up = folder.lastIndexOf('/', folder.length() - 2);
                if (up >= pathStart) {
                    folder = folder.substring(0, up + 1);
                }
            } else {
                break;
            }
        }
        return folder + href;
    }

    /** file:///android_asset/… 주소에서 assets 폴더 안의 경로. */
    private static String assetPath(String url) {
        String path = url.substring("file:///android_asset/".length());
        int cut = path.indexOf('#');
        if (cut >= 0) {
            path = path.substring(0, cut);
        }
        cut = path.indexOf('?');
        if (cut >= 0) {
            path = path.substring(0, cut);
        }
        return unescape(path);
    }

    private byte[] asset(String path) {
        try {
            InputStream in = getContext().getAssets().open(path);
            try {
                ByteArrayOutputStream out = new ByteArrayOutputStream();
                byte[] buffer = new byte[4096];
                int n;
                while ((n = in.read(buffer)) > 0) {
                    out.write(buffer, 0, n);
                }
                return out.toByteArray();
            } finally {
                in.close();
            }
        } catch (java.io.IOException e) {
            return null;
        }
    }

    private static String utf8(byte[] bytes) {
        try {
            return new String(bytes, "UTF-8");
        } catch (java.io.UnsupportedEncodingException e) {
            return "";
        }
    }

    /** %41 같은 표기를 글자로. */
    private static String unescape(String text) {
        if (text.indexOf('%') < 0) {
            return text;
        }
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        byte[] bytes;
        try {
            bytes = text.getBytes("UTF-8");
        } catch (java.io.UnsupportedEncodingException e) {
            return text;
        }
        for (int i = 0; i < bytes.length; i++) {
            if (bytes[i] == '%' && i + 2 < bytes.length) {
                int high = Character.digit((char) bytes[i + 1], 16);
                int low = Character.digit((char) bytes[i + 2], 16);
                if (high >= 0 && low >= 0) {
                    out.write(high * 16 + low);
                    i += 2;
                    continue;
                }
            }
            out.write(bytes[i]);
        }
        return utf8(out.toByteArray());
    }

    private static String escape(String text) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            if (c == '<') {
                out.append("&lt;");
            } else if (c == '>') {
                out.append("&gt;");
            } else if (c == '&') {
                out.append("&amp;");
            } else if (c == '"') {
                out.append("&quot;");
            } else {
                out.append(c);
            }
        }
        return out.toString();
    }

    private static String[] split(String text, char separator) {
        ArrayList<String> parts = new ArrayList<String>();
        int from = 0;
        while (true) {
            int next = text.indexOf(separator, from);
            if (next < 0) {
                parts.add(text.substring(from));
                break;
            }
            parts.add(text.substring(from, next));
            from = next + 1;
        }
        return parts.toArray(new String[parts.size()]);
    }

    /** base64를 바이트들로. 모르는 글자는 건너뛴다. */
    private static byte[] base64(String text) {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        int bits = 0;
        int count = 0;
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            int value;
            if (c >= 'A' && c <= 'Z') {
                value = c - 'A';
            } else if (c >= 'a' && c <= 'z') {
                value = c - 'a' + 26;
            } else if (c >= '0' && c <= '9') {
                value = c - '0' + 52;
            } else if (c == '+' || c == '-') {
                value = 62;
            } else if (c == '/' || c == '_') {
                value = 63;
            } else {
                continue;
            }
            bits = (bits << 6) | value;
            count++;
            if (count == 4) {
                out.write(bits >> 16);
                out.write(bits >> 8);
                out.write(bits);
                bits = 0;
                count = 0;
            }
        }
        if (count == 3) {
            out.write(bits >> 10);
            out.write(bits >> 2);
        } else if (count == 2) {
            out.write(bits >> 4);
        }
        return out.toByteArray();
    }

    // ---- 지나온 문서 ----

    public boolean canGoBack() {
        return at > 0;
    }

    public void goBack() {
        goBackOrForward(-1);
    }

    public boolean canGoForward() {
        return at + 1 < history.size();
    }

    public void goForward() {
        goBackOrForward(1);
    }

    public boolean canGoBackOrForward(int steps) {
        int target = at + steps;
        return target >= 0 && target < history.size();
    }

    public void goBackOrForward(int steps) {
        if (steps != 0 && canGoBackOrForward(steps)) {
            at += steps;
            show(history.get(at), false);
        }
    }

    public void reload() {
        if (at >= 0) {
            Entry old = history.get(at);
            // 주소에서 온 문서는 다시 가져온다. 앱이 준 글은 그대로 다시 보여 준다.
            if (old.url != null && old.base != null && old.url.equals(old.base)) {
                old = fetch(old.url);
                history.set(at, old);
            }
            show(old, true);
        }
    }

    public void stopLoading() {
    }

    public void clearHistory() {
        if (at >= 0) {
            Entry now = history.get(at);
            history.clear();
            history.add(now);
            at = 0;
        }
    }

    public void clearCache(boolean includeDiskFiles) {
    }

    public void clearFormData() {
    }

    public void clearView() {
        column.removeAllViews();
    }

    public String getUrl() {
        return at >= 0 ? history.get(at).url : null;
    }

    public String getOriginalUrl() {
        return getUrl();
    }

    public String getTitle() {
        return title;
    }

    public Bitmap getFavicon() {
        return null;
    }

    public int getProgress() {
        return 100;
    }

    public int getContentHeight() {
        return column.getHeight();
    }

    public float getScale() {
        return 1f;
    }

    public void setInitialScale(int scaleInPercent) {
    }

    public boolean zoomIn() {
        return false;
    }

    public boolean zoomOut() {
        return false;
    }

    public boolean pageUp(boolean top) {
        scrollTo(0, top ? 0 : Math.max(0, getScrollY() - getHeight()));
        return true;
    }

    public boolean pageDown(boolean bottom) {
        scrollTo(0, bottom ? column.getHeight() : getScrollY() + getHeight());
        return true;
    }

    public void onPause() {
    }

    public void onResume() {
    }

    public void pauseTimers() {
    }

    public void resumeTimers() {
    }

    public void destroy() {
        column.removeAllViews();
        client = null;
        chrome = null;
    }

    public void freeMemory() {
    }

    public void setNetworkAvailable(boolean networkUp) {
    }

    public void setHorizontalScrollbarOverlay(boolean overlay) {
    }

    public void setVerticalScrollbarOverlay(boolean overlay) {
    }

    public WebBackForwardList saveState(Bundle outState) {
        return null;
    }

    public WebBackForwardList restoreState(Bundle inState) {
        return null;
    }

    public void setRendererPriorityPolicy(int rendererRequestedPriority, boolean waivedWhenNotVisible) {
    }
}
