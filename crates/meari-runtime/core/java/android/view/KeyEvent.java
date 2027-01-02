/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

/** 키 하나를 누르거나 뗀 것. */
public class KeyEvent {
    /** 키가 눌린 채인지 따라가는 것. 메아리는 따라가지 않는다: 기억하는 것이 없다고 답한다. */
    public static class DispatcherState {
        static final DispatcherState SHARED = new DispatcherState();

        public DispatcherState() {
        }

        public void reset() {
        }

        public void reset(Object target) {
        }

        public void startTracking(KeyEvent event, Object target) {
        }

        public boolean isTracking(KeyEvent event) {
            return false;
        }

        public void performedLongPress(KeyEvent event) {
        }

        public void handleUpEvent(KeyEvent event) {
        }
    }

    public static final int ACTION_DOWN = 0;
    public static final int ACTION_UP = 1;

    public static final int KEYCODE_UNKNOWN = 0;
    public static final int KEYCODE_HOME = 3;
    public static final int KEYCODE_BACK = 4;
    public static final int KEYCODE_0 = 7;
    public static final int KEYCODE_1 = 8;
    public static final int KEYCODE_2 = 9;
    public static final int KEYCODE_3 = 10;
    public static final int KEYCODE_4 = 11;
    public static final int KEYCODE_5 = 12;
    public static final int KEYCODE_6 = 13;
    public static final int KEYCODE_7 = 14;
    public static final int KEYCODE_8 = 15;
    public static final int KEYCODE_9 = 16;
    public static final int KEYCODE_DPAD_UP = 19;
    public static final int KEYCODE_DPAD_DOWN = 20;
    public static final int KEYCODE_DPAD_LEFT = 21;
    public static final int KEYCODE_DPAD_RIGHT = 22;
    public static final int KEYCODE_DPAD_CENTER = 23;
    public static final int KEYCODE_VOLUME_UP = 24;
    public static final int KEYCODE_VOLUME_DOWN = 25;
    public static final int KEYCODE_A = 29;
    public static final int KEYCODE_B = 30;
    public static final int KEYCODE_C = 31;
    public static final int KEYCODE_D = 32;
    public static final int KEYCODE_E = 33;
    public static final int KEYCODE_F = 34;
    public static final int KEYCODE_G = 35;
    public static final int KEYCODE_H = 36;
    public static final int KEYCODE_I = 37;
    public static final int KEYCODE_J = 38;
    public static final int KEYCODE_K = 39;
    public static final int KEYCODE_L = 40;
    public static final int KEYCODE_M = 41;
    public static final int KEYCODE_N = 42;
    public static final int KEYCODE_O = 43;
    public static final int KEYCODE_P = 44;
    public static final int KEYCODE_Q = 45;
    public static final int KEYCODE_R = 46;
    public static final int KEYCODE_S = 47;
    public static final int KEYCODE_T = 48;
    public static final int KEYCODE_U = 49;
    public static final int KEYCODE_V = 50;
    public static final int KEYCODE_W = 51;
    public static final int KEYCODE_X = 52;
    public static final int KEYCODE_Y = 53;
    public static final int KEYCODE_Z = 54;
    public static final int KEYCODE_COMMA = 55;
    public static final int KEYCODE_PERIOD = 56;
    public static final int KEYCODE_TAB = 61;
    public static final int KEYCODE_SPACE = 62;
    public static final int KEYCODE_ENTER = 66;
    public static final int KEYCODE_DEL = 67;
    public static final int KEYCODE_MENU = 82;
    public static final int KEYCODE_SEARCH = 84;

    private final long downTime;
    private final long eventTime;
    private final int action;
    private final int code;
    private final int repeat;

    public KeyEvent(int action, int code) {
        this(0, 0, action, code, 0);
    }

    public KeyEvent(long downTime, long eventTime, int action, int code, int repeat) {
        this.downTime = downTime;
        this.eventTime = eventTime;
        this.action = action;
        this.code = code;
        this.repeat = repeat;
    }

    public final int getAction() {
        return action;
    }

    public final int getKeyCode() {
        return code;
    }

    /** 키를 누르고 있어서 되풀이된 횟수. 처음 누른 것은 0. */
    /** 키보드가 보낸 날것의 번호. 메아리는 알려 주지 않는다. */
    public final int getScanCode() {
        return 0;
    }

    public final int getRepeatCount() {
        return repeat;
    }

    public final long getDownTime() {
        return downTime;
    }

    public final long getEventTime() {
        return eventTime;
    }

    public final int getMetaState() {
        return 0;
    }

    /** 이 키가 찍는 글자. 글자를 찍지 않는 키면 0. Shift 같은 보조 키는 아직 보지 않는다. */
    public int getUnicodeChar() {
        if (code >= KEYCODE_0 && code <= KEYCODE_9) {
            return '0' + (code - KEYCODE_0);
        }
        if (code >= KEYCODE_A && code <= 54) {
            return 'a' + (code - KEYCODE_A);
        }
        // 숫자판의 0~9.
        if (code >= 144 && code <= 153) {
            return '0' + (code - 144);
        }
        switch (code) {
            case KEYCODE_COMMA:
                return ',';
            case KEYCODE_PERIOD:
            case 158:
                return '.';
            case KEYCODE_SPACE:
                return ' ';
            case 69:
            case 156:
                return '-';
            default:
                return 0;
        }
    }

    public final boolean isShiftPressed() {
        return false;
    }

    public final boolean isAltPressed() {
        return false;
    }

    @Override
    public String toString() {
        return "KeyEvent { action=" + action + ", keyCode=" + code + " }";
    }
}
