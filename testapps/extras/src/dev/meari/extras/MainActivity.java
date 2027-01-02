package dev.meari.extras;

import android.app.Activity;
import android.app.AlertDialog;
import android.content.Context;
import android.content.DialogInterface;
import android.content.Intent;
import android.graphics.Canvas;
import android.os.Bundle;
import android.os.CountDownTimer;
import android.os.Environment;
import android.os.Vibrator;
import android.util.AttributeSet;
import android.util.Base64;
import android.view.LayoutInflater;
import android.view.View;
import android.view.WindowManager;
import android.widget.ArrayAdapter;
import android.widget.NumberPicker;
import android.widget.TextView;
import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;

/**
 * 자잘한 부품 테스트 앱: 권한 묻기, 종류로 찾는 서비스, 거꾸로 세는 타이머, 숫자 고르기,
 * 안드로이드 자체의 색, 공유 저장소(없음), Base64, 어댑터를 쓰는 대화 상자.
 */
public class MainActivity extends Activity {
    /** 화면 XML에 `<view class=…>`로 적는 뷰: 안드로이드 자체의 색으로 칠한다. */
    public static class Swatch extends View {
        public Swatch(Context context, AttributeSet attrs) {
            super(context, attrs);
        }

        @Override
        protected void onMeasure(int widthSpec, int heightSpec) {
            // 부모가 준 조건에 맞춘 크기.
            setMeasuredDimension(resolveSize(500, widthSpec),
                    resolveSizeAndState(500, heightSpec, 0));
        }

        @Override
        protected void onDraw(Canvas canvas) {
            canvas.drawColor(getResources().getColor(android.R.color.holo_red_dark));
        }
    }

    private TextView status;
    private TextView timerText;
    private CountDownTimer timer;
    private int ticks;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        setContentView(R.layout.main);
        status = (TextView) findViewById(R.id.status);
        timerText = (TextView) findViewById(R.id.timer);
        status.setText(facts());

        final NumberPicker picker = (NumberPicker) findViewById(R.id.picker);
        picker.setMinValue(1);
        picker.setMaxValue(3);
        picker.setValue(2);
        picker.setOnValueChangedListener(new NumberPicker.OnValueChangeListener() {
            public void onValueChange(NumberPicker p, int oldVal, int newVal) {
                timerText.setText("숫자: " + oldVal + " → " + newVal + " (" + p.getValue() + ")");
            }
        });

        findViewById(R.id.ask).setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                requestPermissions(new String[] {"android.permission.CAMERA",
                        "android.permission.WRITE_EXTERNAL_STORAGE"}, 7);
                timerText.setText("권한: 물음");
            }
        });
        findViewById(R.id.count).setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                ticks = 0;
                timer = new CountDownTimer(3000, 1000) {
                    public void onTick(long left) {
                        ticks++;
                        timerText.setText("타이머: " + ticks + "번째, 남은 " + left);
                    }

                    public void onFinish() {
                        timerText.setText("타이머: 끝 (" + ticks + "번)");
                    }
                }.start();
            }
        });
        findViewById(R.id.stop).setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                if (timer != null) {
                    timer.cancel();
                    timerText.setText("타이머: 멈춤 (" + ticks + "번)");
                }
            }
        });
        findViewById(R.id.choose).setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                final ArrayAdapter<String> adapter = new ArrayAdapter<String>(MainActivity.this,
                        android.R.layout.simple_list_item_1, new String[] {"사과", "배", "감"});
                new AlertDialog.Builder(MainActivity.this)
                        .setTitle("과일")
                        .setAdapter(adapter, new DialogInterface.OnClickListener() {
                            public void onClick(DialogInterface dialog, int which) {
                                timerText.setText("고름: " + adapter.getItem(which));
                            }
                        })
                        .show();
            }
        });
    }

    @Override
    public void onRequestPermissionsResult(int code, String[] permissions, int[] results) {
        StringBuilder out = new StringBuilder("권한 " + code + ":");
        for (int i = 0; i < permissions.length; i++) {
            out.append(' ').append(permissions[i].substring(permissions[i].lastIndexOf('.') + 1))
                    .append('=').append(results[i]);
        }
        timerText.setText(out);
    }

    private String facts() {
        StringBuilder out = new StringBuilder();
        // 종류로 찾는 서비스.
        out.append(getSystemService(WindowManager.class) != null)
                .append(getSystemService(LayoutInflater.class) != null)
                .append(getSystemService(Vibrator.class) != null)
                .append(getSystemService(java.util.Timer.class) == null);
        // 안드로이드 자체의 색.
        out.append(' ').append(Integer.toHexString(getResources().getColor(android.R.color.white)))
                .append(' ').append(Integer.toHexString(getResources().getColor(R.color.leaf)))
                .append(' ').append(getResources().getColor(android.R.color.transparent));
        // 공유 저장소: 저장 폴더 없이 열렸으면 없다고 답하고 쓸 수 없다. 있으면 앱만의 자리다.
        out.append(' ').append(Environment.getExternalStorageState());
        File shared = new File(Environment.getExternalStorageDirectory(), "meari.txt");
        try {
            new FileOutputStream(shared).close();
            out.append(" 써짐");
        } catch (IOException e) {
            out.append(" 못씀");
        }
        out.append(shared.exists());
        File sdcard = new File("/sdcard/meari.txt");
        out.append(sdcard.exists()).append(' ').append(getExternalFilesDir("Pictures"))
                .append(' ').append(getExternalCacheDir() != null);
        // Base64.
        byte[] bytes = {(byte) 0xfb, (byte) 0xff, 0, 1, 2};
        out.append(' ').append(Base64.encodeToString(bytes, Base64.NO_WRAP))
                .append(' ').append(Base64.encodeToString(bytes, Base64.URL_SAFE | Base64.NO_PADDING
                        | Base64.NO_WRAP))
                .append(' ').append(Base64.decode("+/8AAQI=", Base64.DEFAULT).length)
                .append(Base64.encodeToString(bytes, Base64.DEFAULT).endsWith("\n"));
        // 새 번호와 자잘한 것.
        int first = View.generateViewId();
        out.append(' ').append(View.generateViewId() - first).append(first > 0 && first < 0x01000000);
        Intent intent = new Intent().setPackage("다른.앱").putExtra("목록", new String[] {"a", "b"});
        out.append(' ').append(intent.getPackage()).append(intent.getStringArrayExtra("목록").length);
        out.append(' ').append(shouldShowRequestPermissionRationale("android.permission.CAMERA"));
        return out.toString();
    }
}
