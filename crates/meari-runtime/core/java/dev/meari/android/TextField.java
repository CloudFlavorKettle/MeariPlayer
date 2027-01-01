/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.android;

import android.content.Context;
import android.view.KeyEvent;
import android.widget.TextView;

/**
 * 설정 화면의 글자 입력 대화 상자가 쓰는 한 줄 입력 칸. 키보드로 글자를 덧붙이고
 * 지우기만 한다 (커서 옮기기, 한글 입력은 아직 없다). 앱이 쓰는 입력창(EditText)은 아니다.
 */
public final class TextField extends TextView {
    private final StringBuilder value = new StringBuilder();
    private boolean digitsOnly;

    public TextField(Context context) {
        super(context);
        setFocusable(true);
        setPadding(8, 8, 8, 8);
        setBackgroundColor(Host.darkTheme() ? 0xFF303030 : 0xFFEEEEEE);
        show();
    }

    public void setDigitsOnly(boolean digitsOnly) {
        this.digitsOnly = digitsOnly;
    }

    public void setValue(String text) {
        value.setLength(0);
        if (text != null) {
            value.append(text);
        }
        show();
    }

    public String getValue() {
        return value.toString();
    }

    private void show() {
        setText(value + "_");
    }

    @Override
    public boolean onKeyDown(int keyCode, KeyEvent event) {
        if (keyCode == KeyEvent.KEYCODE_DEL) {
            if (value.length() > 0) {
                value.setLength(value.length() - 1);
                show();
            }
            return true;
        }
        int c = event.getUnicodeChar();
        if (c == 0 || (digitsOnly && (c < '0' || c > '9'))) {
            return false;
        }
        value.append((char) c);
        show();
        return true;
    }
}
