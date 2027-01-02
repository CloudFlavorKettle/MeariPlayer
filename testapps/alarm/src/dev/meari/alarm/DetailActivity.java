package dev.meari.alarm;

import android.app.Activity;
import android.os.Bundle;
import android.widget.TextView;

/** 알림을 누르면 열리는 화면. */
public class DetailActivity extends Activity {
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        TextView text = new TextView(this);
        text.setText("자세히: " + getIntent().getStringExtra("from") + "에서 옴");
        setContentView(text);
    }
}
