/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.method;

import android.text.Editable;
import android.view.KeyEvent;
import android.view.View;

/** 키를 글로 바꾸는 방법. 메아리의 입력창은 이것을 부르지 않는다 (입력 종류로 가린다). */
public interface KeyListener {
    int getInputType();

    boolean onKeyDown(View view, Editable text, int keyCode, KeyEvent event);

    boolean onKeyUp(View view, Editable text, int keyCode, KeyEvent event);

    boolean onKeyOther(View view, Editable text, KeyEvent event);

    void clearMetaKeyState(View view, Editable content, int states);
}
