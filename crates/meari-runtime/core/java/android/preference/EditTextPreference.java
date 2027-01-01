/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.preference;

import android.app.AlertDialog;
import android.content.Context;
import android.content.DialogInterface;
import android.util.AttributeSet;
import android.text.InputType;
import android.widget.EditText;
import dev.meari.android.Host;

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
        final EditText field = new EditText(getContext());
        field.setSingleLine(true);
        if (digitsOnly) {
            field.setInputType(InputType.TYPE_CLASS_NUMBER);
        }
        field.setText(text);
        field.setSelection(field.getText().length());
        new AlertDialog.Builder(getContext())
                .setTitle(getDialogTitle())
                .setView(field)
                .setPositiveButton("확인", new DialogInterface.OnClickListener() {
                    @Override
                    public void onClick(DialogInterface dialog, int which) {
                        String typed = field.getText().toString();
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
