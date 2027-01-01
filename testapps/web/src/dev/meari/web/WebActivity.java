package dev.meari.web;

import android.app.Activity;
import android.graphics.Bitmap;
import android.os.Bundle;
import android.view.View;
import android.webkit.WebChromeClient;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

/**
 * 웹 화면 테스트 앱: 앱 안의 문서(assets)를 웹 화면(WebView)으로 보여 준다. 링크로 다른
 * 문서에 가고 돌아오며, 앱만의 주소(app://…)는 앱이 가로채고, 제목과 일어난 일을 위에 적는다.
 */
public class WebActivity extends Activity {
    private TextView label;
    private TextView events;
    private WebView web;
    private final StringBuilder log = new StringBuilder();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);

        label = new TextView(this);
        label.setText("제목 없음");
        root.addView(label);
        events = new TextView(this);
        events.setText("일:");
        root.addView(events);

        LinearLayout row = new LinearLayout(this);
        Button back = new Button(this);
        back.setText("뒤로");
        back.setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                if (web.canGoBack()) {
                    web.goBack();
                } else {
                    say("처음");
                }
            }
        });
        row.addView(back);
        Button plain = new Button(this);
        plain.setText("글 넣기");
        plain.setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                web.loadData("<h3>넣은 글</h3><p>a &lt; b</p>", "text/html", "utf-8");
            }
        });
        row.addView(plain);
        Button bigger = new Button(this);
        bigger.setText("크게");
        bigger.setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                web.getSettings().setTextZoom(200);
            }
        });
        row.addView(bigger);
        root.addView(row);

        web = new WebView(this);
        web.getSettings().setJavaScriptEnabled(true);
        web.setWebViewClient(new WebViewClient() {
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, String url) {
                if (url.startsWith("app://")) {
                    say("앱이 받음(" + url + ")");
                    return true;
                }
                return false;
            }

            @Override
            public void onPageStarted(WebView view, String url, Bitmap favicon) {
                log.setLength(0);
                say("시작");
            }

            @Override
            public void onPageFinished(WebView view, String url) {
                say("끝(" + url.substring(url.lastIndexOf('/') + 1) + ")");
            }

            @Override
            public void onReceivedError(WebView view, int code, String description, String url) {
                say("오류" + code);
            }
        });
        web.setWebChromeClient(new WebChromeClient() {
            @Override
            public void onReceivedTitle(WebView view, String title) {
                label.setText("제목: " + title);
            }
        });
        root.addView(web, new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, 0, 1));
        setContentView(root);

        web.loadUrl("file:///android_asset/index.html");
    }

    private void say(String what) {
        log.append(' ').append(what);
        events.setText("일:" + log);
    }
}
