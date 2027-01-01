package dev.meari.motion;

import android.app.Activity;
import android.content.Intent;
import android.os.Bundle;
import android.os.Handler;
import android.os.Message;
import android.view.KeyEvent;
import android.view.View;
import android.widget.TextView;

/**
 * 스레드·입력 테스트 앱의 첫 화면.
 * - 1초마다 Handler에 맡긴 일이 돌아 "N초"를 올린다.
 * - 공이 벽에서 튕기면 스레드가 보낸 쪽지를 받아 "튕김 N번"을 적는다.
 * - 화면이 가려지면(onPause) 스레드를 멈추고, 다시 보이면(onResume) 시작한다.
 */
public class MotionActivity extends Activity {
    static final int ASK_INFO = 5;

    private TextView clock;
    private TextView events;
    private Track track;
    private int seconds;
    private int otherKeys;
    private final StringBuilder life = new StringBuilder();

    private final Handler handler = new Handler() {
        @Override
        public void handleMessage(Message message) {
            if (message.what == Track.BOUNCED) {
                events.setText("튕김 " + message.arg1 + "번");
            }
        }
    };

    private final Runnable everySecond = new Runnable() {
        @Override
        public void run() {
            seconds++;
            showClock();
            handler.postDelayed(this, 1000);
        }
    };

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.main);
        clock = (TextView) findViewById(R.id.clock);
        events = (TextView) findViewById(R.id.events);
        track = (Track) findViewById(R.id.track);
        track.setHandler(handler);
        findViewById(R.id.info).setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                Intent intent = new Intent(MotionActivity.this, InfoActivity.class);
                intent.putExtra("title", "설명");
                startActivityForResult(intent, ASK_INFO);
            }
        });
        life.append("만듦");
        showClock();
    }

    @Override
    protected void onResume() {
        super.onResume();
        life.append(" 보임");
        track.start();
        handler.postDelayed(everySecond, 1000);
        showClock();
    }

    @Override
    protected void onPause() {
        super.onPause();
        life.append(" 가려짐");
        handler.removeCallbacks(everySecond);
        track.stop();
        life.append(track.isRunning() ? "(스레드 남음)" : "(스레드 끝)");
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        String word = data == null ? "없음" : data.getStringExtra("word");
        events.setText("설명 닫힘: 요청 " + request + ", 결과 " + result + ", 말 " + word);
    }

    @Override
    public boolean onKeyDown(int keyCode, KeyEvent event) {
        // 공이 받지 않은 키가 여기로 온다. 뒤로 가기는 기본 동작(앱 닫기)에 맡긴다.
        if (keyCode != KeyEvent.KEYCODE_BACK) {
            otherKeys++;
            events.setText("다른 키 " + otherKeys + "번 (번호 " + keyCode + ")");
            return true;
        }
        return super.onKeyDown(keyCode, event);
    }

    private void showClock() {
        clock.setText(seconds + "초 / " + life);
    }
}
