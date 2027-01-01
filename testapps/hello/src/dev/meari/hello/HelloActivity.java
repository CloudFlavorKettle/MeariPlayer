package dev.meari.hello;

import android.app.Activity;
import android.os.Bundle;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

/** 1단계 테스트 앱: 버튼을 누르면 글자가 바뀐다. XML 레이아웃·AndroidX 없음. */
public class HelloActivity extends Activity {
    private TextView label;
    private int count;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);

        label = new TextView(this);
        label.setText("안녕");
        root.addView(label);

        Button button = new Button(this);
        button.setText("눌러 보세요");
        button.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                count++;
                label.setText("메아리! " + count + "번 눌렀어요");
            }
        });
        root.addView(button);

        setContentView(root);
    }
}
