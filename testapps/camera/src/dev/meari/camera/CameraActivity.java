package dev.meari.camera;

import android.app.Activity;
import android.hardware.Camera;
import android.os.Bundle;
import android.widget.TextView;

/**
 * "없는 기능 때문에 켜지지 않는 앱"의 본보기: 카메라를 쓴다. 메아리에는 카메라가 없어서
 * 이 앱은 켜지지 않고, 관리 창과 `meari check`가 그 까닭을 보여 주는지 확인하는 데 쓴다.
 */
@SuppressWarnings("deprecation")
public class CameraActivity extends Activity {
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        TextView label = new TextView(this);
        label.setText("카메라");
        setContentView(label);

        Camera camera = Camera.open();
        camera.startPreview();
    }
}
