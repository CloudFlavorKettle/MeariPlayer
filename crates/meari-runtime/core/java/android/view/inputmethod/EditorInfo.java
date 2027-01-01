/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.inputmethod;

import android.text.InputType;

/** 입력창과 키보드 사이의 약속. 메아리에는 화면 키보드가 없어서, Enter를 눌렀을 때
 *  앱에 알릴 동작 번호들만 쓰인다. */
public class EditorInfo implements InputType {
    public static final int IME_MASK_ACTION = 0x000000ff;
    public static final int IME_ACTION_UNSPECIFIED = 0x00000000;
    public static final int IME_ACTION_NONE = 0x00000001;
    public static final int IME_ACTION_GO = 0x00000002;
    public static final int IME_ACTION_SEARCH = 0x00000003;
    public static final int IME_ACTION_SEND = 0x00000004;
    public static final int IME_ACTION_NEXT = 0x00000005;
    public static final int IME_ACTION_DONE = 0x00000006;
    public static final int IME_ACTION_PREVIOUS = 0x00000007;
    public static final int IME_FLAG_NO_FULLSCREEN = 0x02000000;
    public static final int IME_FLAG_NAVIGATE_PREVIOUS = 0x04000000;
    public static final int IME_FLAG_NAVIGATE_NEXT = 0x08000000;
    public static final int IME_FLAG_NO_EXTRACT_UI = 0x10000000;
    public static final int IME_FLAG_NO_ACCESSORY_ACTION = 0x20000000;
    public static final int IME_FLAG_NO_ENTER_ACTION = 0x40000000;
    public static final int IME_NULL = 0x00000000;

    public int inputType = TYPE_NULL;
    public int imeOptions = IME_NULL;
}
