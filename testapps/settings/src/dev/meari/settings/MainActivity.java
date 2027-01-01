package dev.meari.settings;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.Dialog;
import android.content.DialogInterface;
import android.content.Intent;
import android.content.SharedPreferences;
import android.os.Bundle;
import android.preference.PreferenceManager;
import android.view.View;
import android.widget.TextView;
import android.widget.Toast;

/**
 * 대화 상자·알림·설정 화면 테스트 앱의 첫 화면.
 * 단추의 onClick은 화면 XML에 메서드 이름으로 적혀 있다.
 */
public class MainActivity extends Activity {
    private static final int DIALOG_ASK = 1;

    private TextView status;
    private int asked;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.main);
        status = (TextView) findViewById(R.id.status);
    }

    /** 설정 화면에서 돌아올 때마다 저장된 값을 다시 읽어 보여 준다. */
    @Override
    protected void onResume() {
        super.onResume();
        SharedPreferences prefs = PreferenceManager.getDefaultSharedPreferences(this);
        String text = "소리 " + (prefs.getBoolean("sound", false) ? "켬" : "끔")
                + ", 난이도 " + prefs.getString("level", "?")
                + ", 판 " + prefs.getString("rounds", "?");
        if (prefs.getBoolean("timed", false)) {
            text += ", " + prefs.getString("seconds", "?") + "초";
        }
        ((TextView) findViewById(R.id.values)).setText(text);
    }

    /** 번호로 부르는 대화 상자: 처음 한 번만 만들어지고 다시 쓰인다. */
    @Override
    protected Dialog onCreateDialog(int id) {
        if (id != DIALOG_ASK) {
            return null;
        }
        return new AlertDialog.Builder(this)
                .setTitle("묻기")
                .setMessage(R.string.ask_message)
                .setPositiveButton(R.string.yes, new DialogInterface.OnClickListener() {
                    @Override
                    public void onClick(DialogInterface dialog, int which) {
                        status.setText("다시 시작함 (" + which + ")");
                    }
                })
                .setNegativeButton(R.string.no, new DialogInterface.OnClickListener() {
                    @Override
                    public void onClick(DialogInterface dialog, int which) {
                        status.setText("그대로 둠 (" + which + ")");
                    }
                })
                .setOnCancelListener(new DialogInterface.OnCancelListener() {
                    @Override
                    public void onCancel(DialogInterface dialog) {
                        status.setText("대답 안 함");
                    }
                })
                .create();
    }

    @Override
    protected void onPrepareDialog(int id, Dialog dialog) {
        asked++;
        dialog.setTitle("묻기 " + asked + "번째");
    }

    public void ask(View view) {
        showDialog(DIALOG_ASK);
    }

    public void pick(View view) {
        final String[] colors = getResources().getStringArray(R.array.colors);
        new AlertDialog.Builder(this)
                .setTitle("색 고르기")
                .setItems(colors, new DialogInterface.OnClickListener() {
                    @Override
                    public void onClick(DialogInterface dialog, int which) {
                        status.setText(colors[which]);
                    }
                })
                .show();
    }

    public void toast(View view) {
        Toast.makeText(this, "안녕하세요", Toast.LENGTH_SHORT).show();
    }

    public void openSettings(View view) {
        startActivity(new Intent(this, SettingsActivity.class));
    }
}
