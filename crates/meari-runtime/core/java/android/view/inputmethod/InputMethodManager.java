/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.inputmethod;

import android.os.IBinder;
import android.view.View;

/**
 * 화면 키보드를 띄우고 내리는 창구. 메아리는 컴퓨터의 키보드를 쓰므로 화면 키보드가
 * 없다: 띄우거나 내리라는 말에는 "한 일이 없다"고 대답한다.
 */
public final class InputMethodManager {
    public static final int SHOW_IMPLICIT = 0x0001;
    public static final int SHOW_FORCED = 0x0002;
    public static final int HIDE_IMPLICIT_ONLY = 0x0001;
    public static final int HIDE_NOT_ALWAYS = 0x0002;
    public static final int RESULT_UNCHANGED_SHOWN = 0;
    public static final int RESULT_UNCHANGED_HIDDEN = 1;
    public static final int RESULT_SHOWN = 2;
    public static final int RESULT_HIDDEN = 3;

    public InputMethodManager() {
    }

    /** 켜져 있는 화면 키보드들. 메아리에는 없다. */
    public java.util.List<Object> getEnabledInputMethodList() {
        return new java.util.ArrayList<Object>();
    }

    public java.util.List<Object> getInputMethodList() {
        return new java.util.ArrayList<Object>();
    }

    public boolean showSoftInput(View view, int flags) {
        return false;
    }

    public boolean hideSoftInputFromWindow(IBinder windowToken, int flags) {
        return false;
    }

    public void toggleSoftInput(int showFlags, int hideFlags) {
    }

    public boolean isActive() {
        return true;
    }

    public boolean isActive(View view) {
        return view != null && view.isFocused();
    }

    public void restartInput(View view) {
    }
}
