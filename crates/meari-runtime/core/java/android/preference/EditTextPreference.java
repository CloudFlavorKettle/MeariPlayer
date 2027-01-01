/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.preference;

import android.app.AlertDialog;
import android.content.Context;
import android.content.DialogInterface;
import android.util.AttributeSet;
import dev.meari.android.Host;
import dev.meari.android.TextField;

/** 글자를 적어 넣는 항목. */
public class EditTextPreference extends DialogPreference {
    private String text;
    private boolean digitsOnly;

    public EditTextPreference(Context context, AttributeSet attrs) {
        super(context, attrs);
        if (attrs != null) {
            // inputType 2: 숫자만 (TYPE_CLASS_NUMBER).
            digitsOnly = "2".equals(Host.attr(attrs, "inputType"));
        }
    }

    public EditTextPreference(Context context) {
        this(context, null);
    }

    public void setText(String text) {
        boolean changed = text == null ? this.text != null : !text.equals(this.text);
        this.text = text;
        persistString(text);
        if (changed) {
            notifyChanged();
        }
    }

    public String getText() {
        return text;
    }

    @Override
    protected void onSetInitialValue(boolean restorePersistedValue, Object defaultValue) {
        setText(restorePersistedValue ? getPersistedString(text) : String.valueOf(defaultValue));
    }

    @Override
    protected void onClick() {
        final TextField field = new TextField(getContext());
        field.setDigitsOnly(digitsOnly);
        field.setValue(text);
        new AlertDialog.Builder(getContext())
                .setTitle(getDialogTitle())
                .setView(field)
                .setPositiveButton("확인", new DialogInterface.OnClickListener() {
                    @Override
                    public void onClick(DialogInterface dialog, int which) {
                        String typed = field.getValue();
                        if (callChangeListener(typed)) {
                            setText(typed);
                        }
                    }
                })
                .setNegativeButton("취소", null)
                .show();
        field.requestFocus();
    }

    @Override
    String widgetText() {
        return text;
    }
}
