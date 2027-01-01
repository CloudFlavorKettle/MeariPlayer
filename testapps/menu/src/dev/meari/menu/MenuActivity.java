package dev.meari.menu;

import android.app.Activity;
import android.content.SharedPreferences;
import android.os.Bundle;
import android.view.View;
import android.widget.Button;
import android.widget.TextView;

/**
 * 화면 XML 테스트 앱: 화면을 코드가 아니라 res/layout/main.xml로 만들고, 번호로 뷰를
 * 찾아 쓴다. 메뉴를 숨기고 보이게 하며, 누른 횟수를 설정 저장소에 적어 둔다.
 */
public class MenuActivity extends Activity {
    private static final String KEY = "count";

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        requestWindowFeature(1);
        setContentView(R.layout.main);

        final View menu = findViewById(R.id.menu);
        final View paused = findViewById(R.id.paused);
        final Button count = (Button) findViewById(R.id.count);
        final SharedPreferences prefs = getPreferences(0);

        Board board = (Board) findViewById(R.id.board);
        TextView boardState = (TextView) menu.findViewById(R.id.boardState);
        boardState.setText(board.hadIdInConstructor ? "준비됨" : "번호 없음");

        showCount(count, prefs.getInt(KEY, 0));

        findViewById(R.id.start).setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                menu.setVisibility(View.GONE);
                paused.setVisibility(View.VISIBLE);
            }
        });
        findViewById(R.id.resume).setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                paused.setVisibility(View.GONE);
                menu.setVisibility(View.VISIBLE);
            }
        });
        count.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                int next = prefs.getInt(KEY, 0) + 1;
                prefs.edit().putInt(KEY, next).commit();
                showCount(count, next);
            }
        });
        // 꺼진 버튼은 눌러도 아무 일이 없어야 한다.
        findViewById(R.id.off).setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                ((TextView) findViewById(R.id.title)).setText("꺼진 버튼이 눌렸다");
            }
        });
    }

    private static void showCount(Button button, int count) {
        button.setText(count == 0 ? "센 적 없음" : count + "번 셌음");
    }
}
