/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.content.Context;
import android.content.DialogInterface;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.TextView;

/**
 * "잠깐 기다리세요" 대화 상자: 글과 막대. 끝을 모르는 것(indeterminate)은 막대가 돌지 않고
 * 그대로 서 있다.
 */
public class ProgressDialog extends AlertDialog {
    public static final int STYLE_SPINNER = 0;
    public static final int STYLE_HORIZONTAL = 1;

    private final ProgressBar bar;
    private final TextView text;
    private int style = STYLE_SPINNER;

    public ProgressDialog(Context context) {
        this(context, 0);
    }

    public ProgressDialog(Context context, int theme) {
        super(context, theme);
        LinearLayout box = new LinearLayout(context);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setPadding(16, 12, 16, 12);
        text = new TextView(context);
        bar = new ProgressBar(context);
        box.addView(text);
        box.addView(bar, new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT));
        setView(box);
    }

    public static ProgressDialog show(Context context, CharSequence title, CharSequence message) {
        return show(context, title, message, false, false, null);
    }

    public static ProgressDialog show(Context context, CharSequence title, CharSequence message,
            boolean indeterminate) {
        return show(context, title, message, indeterminate, false, null);
    }

    public static ProgressDialog show(Context context, CharSequence title, CharSequence message,
            boolean indeterminate, boolean cancelable) {
        return show(context, title, message, indeterminate, cancelable, null);
    }

    public static ProgressDialog show(Context context, CharSequence title, CharSequence message,
            boolean indeterminate, boolean cancelable,
            DialogInterface.OnCancelListener cancelListener) {
        ProgressDialog dialog = new ProgressDialog(context);
        dialog.setTitle(title);
        dialog.setMessage(message);
        dialog.setIndeterminate(indeterminate);
        dialog.setCancelable(cancelable);
        dialog.setOnCancelListener(cancelListener);
        dialog.show();
        return dialog;
    }

    @Override
    public void setMessage(CharSequence message) {
        text.setText(message == null ? "" : message);
    }

    public void setProgressStyle(int style) {
        this.style = style;
        bar.setIndeterminate(style == STYLE_SPINNER);
    }

    public void setIndeterminate(boolean indeterminate) {
        bar.setIndeterminate(indeterminate);
    }

    public boolean isIndeterminate() {
        return bar.isIndeterminate();
    }

    public void setProgress(int value) {
        bar.setProgress(value);
    }

    public int getProgress() {
        return bar.getProgress();
    }

    public void setSecondaryProgress(int value) {
        bar.setSecondaryProgress(value);
    }

    public int getSecondaryProgress() {
        return bar.getSecondaryProgress();
    }

    public void setMax(int max) {
        bar.setMax(max);
    }

    public int getMax() {
        return bar.getMax();
    }

    public void incrementProgressBy(int diff) {
        bar.incrementProgressBy(diff);
    }

    public void incrementSecondaryProgressBy(int diff) {
        bar.setSecondaryProgress(bar.getSecondaryProgress() + diff);
    }

    public void setProgressNumberFormat(String format) {
    }

    public void setProgressPercentFormat(java.text.NumberFormat format) {
    }
}
