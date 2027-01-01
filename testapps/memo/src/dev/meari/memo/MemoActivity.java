package dev.meari.memo;

import android.app.Activity;
import android.os.Bundle;
import android.text.Editable;
import android.text.TextWatcher;
import android.view.KeyEvent;
import android.view.View;
import android.view.inputmethod.EditorInfo;
import android.widget.EditText;
import android.widget.TextView;

/**
 * 글자 입력 테스트 앱: 입력창에 쓴 글을 "적기"(또는 Enter)로 위에 보여 준다.
 * 글자가 바뀔 때마다 글자 수를 세고, 숫자 입력창과 여러 줄 입력창도 있다.
 */
public class MemoActivity extends Activity {
    private TextView label;
    private EditText input;
    private EditText number;
    private EditText note;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.main);
        label = (TextView) findViewById(R.id.label);
        input = (EditText) findViewById(R.id.input);
        number = (EditText) findViewById(R.id.number);
        note = (EditText) findViewById(R.id.note);
        final TextView count = (TextView) findViewById(R.id.count);

        // 글자가 바뀔 때마다: 몇 자인지와, 어디에서 몇 자가 빠지고 들어왔는지.
        input.addTextChangedListener(new TextWatcher() {
            private String change = "";

            @Override
            public void beforeTextChanged(CharSequence s, int start, int count, int after) {
            }

            @Override
            public void onTextChanged(CharSequence s, int start, int before, int count) {
                change = start + "에서 -" + before + " +" + count;
            }

            @Override
            public void afterTextChanged(Editable s) {
                count.setText(s.length() + "자 (" + change + ")");
            }
        });
        // 한 줄 입력창에서 Enter를 누르면 "적기"를 누른 것과 같다.
        input.setOnEditorActionListener(new TextView.OnEditorActionListener() {
            @Override
            public boolean onEditorAction(TextView view, int actionId, KeyEvent event) {
                if (actionId == EditorInfo.IME_ACTION_DONE) {
                    write();
                    return true;
                }
                return false;
            }
        });

        findViewById(R.id.write).setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                write();
            }
        });
        findViewById(R.id.clear).setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                // Editable로 지우는 길과 setText로 지우는 길.
                input.getText().clear();
                note.setText("");
            }
        });
        findViewById(R.id.add).setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                String typed = number.getText().toString();
                int value = typed.isEmpty() ? 0 : Integer.parseInt(typed);
                number.setText(String.valueOf(value + 1));
                number.setSelection(number.length());
            }
        });
    }

    private void write() {
        String text = input.getText().toString();
        String more = note.getText().toString();
        if (!more.isEmpty()) {
            text += " / " + more.split("\n", -1).length + "줄";
        }
        String typed = number.getText().toString();
        if (!typed.isEmpty()) {
            text += " / 숫자 " + typed;
        }
        label.setText(text.isEmpty() ? "빈 메모" : text);
    }
}
