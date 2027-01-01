package dev.meari.memo;

import android.app.Activity;
import android.os.Bundle;
import android.view.View;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;

/**
 * 글자 입력 테스트 앱: 입력창에 쓴 글을 버튼을 누르면 위에 보여 준다.
 *
 * 메아리에 아직 입력창(EditText)이 없는 동안에는 "없는 기능 때문에 켜지지 않는 앱"의
 * 본보기로 쓴다 (관리 창이 그 까닭을 보여 주는지 확인).
 */
public class MemoActivity extends Activity {
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);

        final TextView label = new TextView(this);
        label.setText("메모를 써 보세요");
        root.addView(label);

        final EditText input = new EditText(this);
        root.addView(input);

        Button button = new Button(this);
        button.setText("적기");
        button.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                label.setText(input.getText().toString());
            }
        });
        root.addView(button);

        setContentView(root);
    }
}
