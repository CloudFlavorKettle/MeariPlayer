/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.method;

import android.graphics.Rect;
import android.text.Editable;
import android.text.TextWatcher;
import android.view.View;

/** 글자를 점으로 가려 보이는 방법. */
public class PasswordTransformationMethod implements TransformationMethod, TextWatcher {
    private static PasswordTransformationMethod instance;

    public static PasswordTransformationMethod getInstance() {
        if (instance == null) {
            instance = new PasswordTransformationMethod();
        }
        return instance;
    }

    public CharSequence getTransformation(CharSequence source, View view) {
        StringBuilder out = new StringBuilder(source.length());
        for (int i = 0; i < source.length(); i++) {
            out.append('\u2022');
        }
        return out.toString();
    }

    public void onFocusChanged(View view, CharSequence sourceText, boolean focused, int direction,
            Rect previouslyFocusedRect) {
    }

    public void beforeTextChanged(CharSequence s, int start, int count, int after) {
    }

    public void onTextChanged(CharSequence s, int start, int before, int count) {
    }

    public void afterTextChanged(Editable s) {
    }
}
