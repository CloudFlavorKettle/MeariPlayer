/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.widget.FrameLayout;
import android.widget.LinearLayout;
import android.widget.TabHost;
import android.widget.TabWidget;

/** 탭으로 나뉜 화면 (옛 방식). 화면을 따로 정하지 않으면 탭 줄과 내용 자리만 있는 화면이 된다. */
public class TabActivity extends ActivityGroup {
    private static final int ID_HOST = 0x01020012;
    private TabHost host;

    public TabHost getTabHost() {
        if (host == null) {
            android.view.View found = findViewById(ID_HOST);
            if (found instanceof TabHost) {
                host = (TabHost) found;
            } else {
                host = new TabHost(this);
                host.setId(ID_HOST);
                LinearLayout column = new LinearLayout(this);
                column.setOrientation(LinearLayout.VERTICAL);
                TabWidget tabs = new TabWidget(this);
                tabs.setId(0x01020013);
                column.addView(tabs, new LinearLayout.LayoutParams(-1, -2));
                FrameLayout content = new FrameLayout(this);
                content.setId(0x01020011);
                column.addView(content, new LinearLayout.LayoutParams(-1, 0, 1f));
                host.addView(column, new FrameLayout.LayoutParams(-1, -1));
                setContentView(host);
            }
            host.setup(getLocalActivityManager());
        }
        return host;
    }

    public TabWidget getTabWidget() {
        return getTabHost().getTabWidget();
    }

    public void setDefaultTab(String tag) {
    }

    public void setDefaultTab(int index) {
    }
}
