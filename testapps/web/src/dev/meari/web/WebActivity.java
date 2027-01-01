package dev.meari.web;

import android.app.Activity;
import android.os.Bundle;
import android.webkit.WebView;
import android.widget.LinearLayout;
import android.widget.TextView;

/**
 * "없는 기능 때문에 켜지지 않는 앱"의 본보기: 웹 페이지를 보여 주는 뷰(WebView)를 쓴다.
 * 메아리에는 웹 브라우저가 없어서 이 앱은 켜지지 않고, 관리 창과 `meari check`가 그
 * 까닭을 보여 주는지 확인하는 데 쓴다.
 */
public class WebActivity extends Activity {
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);

        TextView label = new TextView(this);
        label.setText("웹 페이지");
        root.addView(label);

        WebView web = new WebView(this);
        web.loadData("<p>안녕</p>", "text/html", "utf-8");
        root.addView(web);

        setContentView(root);
    }
}
