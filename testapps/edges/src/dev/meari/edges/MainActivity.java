package dev.meari.edges;

import android.app.Activity;
import android.content.Context;
import android.content.Intent;
import android.graphics.Insets;
import android.graphics.Paint;
import android.net.Uri;
import android.os.Bundle;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.text.TextPaint;
import android.text.TextUtils;
import android.util.TypedValue;
import android.view.View;
import android.view.ViewGroup;
import android.view.ViewTreeObserver;
import android.view.WindowInsets;
import android.view.WindowManager;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;
import java.io.FileNotFoundException;
import java.nio.charset.Charset;
import java.nio.charset.StandardCharsets;

/**
 * 창 가장자리 알림, 화면이 자리 잡았을 때·그려지기 직전 알림, 글꼴 치수, 진동 테스트 앱.
 * 줄마다 글자 뷰 하나에 결과를 적는다.
 */
public class MainActivity extends Activity {
    private TextView insets;
    private TextView laidOut;
    private TextView drawn;
    private TextView misc;
    private int insetCalls;
    private int layoutCalls;
    private int preDraws;

    private TextView line(LinearLayout root, String text) {
        TextView view = new TextView(this);
        view.setText(text);
        root.addView(view);
        return view;
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        final LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        insets = line(root, "가장자리: 아직");
        laidOut = line(root, "자리: 아직");
        drawn = line(root, "그리기: 아직");
        misc = line(root, "");
        final Button grow = new Button(this);
        grow.setText("넓히기");
        root.addView(grow, new LinearLayout.LayoutParams(120, ViewGroup.LayoutParams.WRAP_CONTENT));
        Button again = new Button(this);
        again.setText("다시 묻기");
        root.addView(again);
        Button buzz = new Button(this);
        buzz.setText("진동");
        root.addView(buzz);
        setContentView(root);

        // 창 가장자리: 알려 주면 그만큼 여백을 준다 (메아리에서는 모두 0).
        root.setOnApplyWindowInsetsListener(new View.OnApplyWindowInsetsListener() {
            public WindowInsets onApplyWindowInsets(View v, WindowInsets in) {
                insetCalls++;
                Insets bars = in.getInsets(WindowInsets.Type.systemBars()
                        | WindowInsets.Type.displayCutout());
                v.setPadding(bars.left, bars.top, bars.right, bars.bottom);
                insets.setText("가장자리 " + insetCalls + "번: " + bars.left + "," + bars.top + ","
                        + bars.right + "," + bars.bottom + " 파인곳 " + in.getDisplayCutout()
                        + " 같은뷰 " + (v == root));
                return in;
            }
        });
        again.setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                root.requestApplyInsets();
            }
        });

        // 자리 잡음: 처음 알림에서 단추의 너비를 읽는다 (onCreate에서는 아직 0이다).
        final int before = grow.getWidth();
        grow.getViewTreeObserver().addOnGlobalLayoutListener(
                new ViewTreeObserver.OnGlobalLayoutListener() {
                    public void onGlobalLayout() {
                        layoutCalls++;
                        laidOut.setText("자리 " + layoutCalls + "번: 전 " + before + " 지금 "
                                + grow.getWidth());
                    }
                });
        grow.setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                ViewGroup.LayoutParams params = grow.getLayoutParams();
                params.width += 40;
                grow.setLayoutParams(params);
            }
        });

        // 그리기 직전: 세 번 알림을 받고 나서 스스로 빠진다.
        final ViewTreeObserver observer = drawn.getViewTreeObserver();
        observer.addOnPreDrawListener(new ViewTreeObserver.OnPreDrawListener() {
            public boolean onPreDraw() {
                preDraws++;
                drawn.setText("그리기 직전 " + preDraws + "번");
                if (preDraws == 3) {
                    drawn.getViewTreeObserver().removeOnPreDrawListener(this);
                }
                return true;
            }
        });

        buzz.setOnClickListener(new View.OnClickListener() {
            public void onClick(View v) {
                Vibrator vibrator = (Vibrator) getSystemService(Context.VIBRATOR_SERVICE);
                vibrator.vibrate(VibrationEffect.createOneShot(50, VibrationEffect.DEFAULT_AMPLITUDE));
                vibrator.vibrate(30);
                String bad;
                try {
                    VibrationEffect.createOneShot(0, 1);
                    bad = "받음";
                } catch (IllegalArgumentException e) {
                    bad = "0은 안 됨";
                }
                misc.setText("진동 있음 " + vibrator.hasVibrator() + ", " + bad);
            }
        });

        misc.setText(facts());
    }

    /** 글꼴 치수와 자잘한 것들. */
    private String facts() {
        StringBuilder out = new StringBuilder();
        TextPaint paint = new TextPaint(Paint.ANTI_ALIAS_FLAG);
        paint.setTextSize(20);
        Paint.FontMetrics metrics = paint.getFontMetrics();
        out.append(metrics.ascent < 0).append(metrics.descent > 0)
                .append(metrics.top <= metrics.ascent).append(metrics.bottom >= metrics.descent);
        out.append(' ').append(paint.getFontSpacing() == metrics.descent - metrics.ascent);
        out.append(' ').append(paint.getFontMetricsInt().descent - paint.getFontMetricsInt().ascent);
        out.append(' ').append(TextUtils.TruncateAt.valueOf("END").ordinal());
        // 글자 인코딩.
        byte[] bytes = "메아리 é".getBytes(StandardCharsets.UTF_8);
        out.append(' ').append(bytes.length).append(new String(bytes, StandardCharsets.UTF_8));
        out.append("é".getBytes(StandardCharsets.ISO_8859_1).length);
        out.append(Charset.forName("utf8").name()).append(Charset.isSupported("EUC-KR"));
        // 테마에는 아직 값이 없다.
        out.append(' ').append(getTheme().resolveAttribute(android.R.attr.textColorPrimary,
                new TypedValue(), true));
        // 다른 앱의 자료는 없다.
        try {
            getContentResolver().openInputStream(Uri.parse("content://nothing/here"));
            out.append(" 열림");
        } catch (FileNotFoundException e) {
            out.append(" 없는자료");
        }
        Throwable thrown = new IllegalStateException("x");
        thrown.addSuppressed(new RuntimeException("y"));
        out.append(' ').append(thrown.getStackTrace().length).append(thrown.getSuppressed().length);
        Intent launch = getPackageManager().getLaunchIntentForPackage(getPackageName());
        out.append(' ').append(launch != null && Intent.ACTION_MAIN.equals(launch.getAction()));
        out.append(getPackageManager().getLaunchIntentForPackage("다른.앱") == null);
        WindowManager.LayoutParams window = getWindow().getAttributes();
        window.layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
        getWindow().setAttributes(window);
        out.append(' ').append(getWindow().getAttributes().layoutInDisplayCutoutMode);
        return out.toString();
    }
}
