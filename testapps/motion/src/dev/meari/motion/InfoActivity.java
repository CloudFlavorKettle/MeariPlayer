package dev.meari.motion;

import android.app.Activity;
import android.content.Intent;
import android.os.Bundle;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

/** 두 번째 화면: 설명을 보여 주고, "닫기"를 누르면 결과를 남기고 닫힌다. */
public class InfoActivity extends Activity {
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        LinearLayout layout = new LinearLayout(this);
        layout.setOrientation(LinearLayout.VERTICAL);

        TextView title = new TextView(this);
        title.setText(getIntent().getStringExtra("title"));
        layout.addView(title);

        TextView text = new TextView(this);
        text.setText(getString(R.string.explanation));
        layout.addView(text);

        Button close = new Button(this);
        close.setText(getString(R.string.close));
        close.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View view) {
                Intent answer = new Intent();
                answer.putExtra("word", "잘 봤어요");
                setResult(7, answer);
                finish();
            }
        });
        layout.addView(close);
        setContentView(layout);
    }
}
