/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

/** 키보드의 종류와 키가 내는 글자. 메아리는 글자를 창에서 따로 받으므로 종류만 답한다. */
public class KeyCharacterMap {
    public static final int VIRTUAL_KEYBOARD = -1;
    public static final int NUMERIC = 1;
    public static final int ALPHA = 3;
    public static final int FULL = 4;

    private static final KeyCharacterMap FULL_KEYBOARD = new KeyCharacterMap();

    private KeyCharacterMap() {
    }

    public static KeyCharacterMap load(int deviceId) {
        return FULL_KEYBOARD;
    }

    public int getKeyboardType() {
        return FULL;
    }

    public int get(int keyCode, int metaState) {
        return 0;
    }

    public boolean isPrintingKey(int keyCode) {
        return false;
    }

    public static boolean deviceHasKey(int keyCode) {
        return keyCode == KeyEvent.KEYCODE_BACK || keyCode == KeyEvent.KEYCODE_MENU;
    }
}
