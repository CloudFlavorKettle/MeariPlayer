package dev.meari.draw;

import android.app.Activity;
import android.os.Bundle;
import android.view.View;

/** 직접 그리기 테스트 앱: onDraw로 그리는 뷰와, 게임처럼 Canvas를 빌려 그리는 SurfaceView. */
public class DrawActivity extends Activity {
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.main);
        final Stage stage = (Stage) findViewById(R.id.stage);
        findViewById(R.id.next).setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                stage.advance();
            }
        });
    }
}
