package dev.meari.pages;

import android.app.Activity;
import android.app.Fragment;
import android.app.FragmentManager;
import android.os.Bundle;
import android.view.View;
import android.widget.TextView;

/**
 * 화면 조각 테스트 앱: XML에 적은 조각, 코드로 넣고 바꾸는 조각(뒤로 가면 되돌아온다),
 * 숨기고 보이기, 대화 상자 조각, 조각이 더하는 메뉴, 조각이 받는 다른 화면의 결과,
 * 그리고 화면 XML의 include·merge.
 */
public class PagesActivity extends Activity {
    private int pages = 1;

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        setContentView(R.layout.main);
        final FragmentManager manager = getFragmentManager();
        manager.beginTransaction().add(R.id.slot, PageFragment.newInstance(1), "page").commit();

        findViewById(R.id.next).setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                pages++;
                manager.beginTransaction()
                        .replace(R.id.slot, PageFragment.newInstance(pages), "page")
                        .addToBackStack("page" + pages)
                        .commit();
            }
        });
        findViewById(R.id.hide).setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                Fragment page = manager.findFragmentById(R.id.slot);
                if (page.isHidden()) {
                    manager.beginTransaction().show(page).commit();
                } else {
                    manager.beginTransaction().hide(page).commit();
                }
            }
        });
        findViewById(R.id.ask).setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                new AskFragment().show(manager, "ask");
            }
        });
        manager.addOnBackStackChangedListener(new FragmentManager.OnBackStackChangedListener() {
            public void onBackStackChanged() {
                say("쌓임" + manager.getBackStackEntryCount());
            }
        });
        // include에 적은 번호가 넣은 뷰의 번호를 덮는다.
        ((TextView) findViewById(R.id.footer)).setText(
                findViewById(R.id.original) == null ? "꼬리말 (번호 바뀜)" : "꼬리말");
    }

    /** 일어난 일을 맨 위의 조각에 적는다. 꼬리말을 누르면 지운다. */
    void say(String what) {
        StatusFragment status = (StatusFragment) getFragmentManager().findFragmentById(R.id.status);
        status.say(what);
    }

    public void clear() {
        ((StatusFragment) getFragmentManager().findFragmentById(R.id.status)).clear();
    }
}
