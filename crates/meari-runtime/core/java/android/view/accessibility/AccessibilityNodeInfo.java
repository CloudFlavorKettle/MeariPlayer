/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.accessibility;

/**
 * 화면 읽어 주기 같은 도움 기능에 뷰를 설명하는 것. 메아리에는 그런 도움 기능이 이어져 있지
 * 않아서 적은 것을 쓰는 곳이 없다: 받기만 한다.
 */
public class AccessibilityNodeInfo {
    private CharSequence className;
    private CharSequence text;
    private CharSequence description;

    public AccessibilityNodeInfo() {
    }

    public void setClassName(CharSequence className) {
        this.className = className;
    }

    public CharSequence getClassName() {
        return className;
    }

    public void setText(CharSequence text) {
        this.text = text;
    }

    public CharSequence getText() {
        return text;
    }

    public void setContentDescription(CharSequence contentDescription) {
        description = contentDescription;
    }

    public CharSequence getContentDescription() {
        return description;
    }

    public void setClickable(boolean clickable) {
    }

    public void setCheckable(boolean checkable) {
    }

    public void setChecked(boolean checked) {
    }

    public void setEnabled(boolean enabled) {
    }

    public void setSelected(boolean selected) {
    }

    public void setHeading(boolean isHeading) {
    }

    public void addAction(int action) {
    }

    public void addAction(AccessibilityAction action) {
    }

    public boolean removeAction(AccessibilityAction action) {
        return false;
    }

    /** 도움 기능이 뷰에 시킬 수 있는 일 하나. 번호와 이름만 담는다. */
    public static final class AccessibilityAction {
        public static final AccessibilityAction ACTION_FOCUS = new AccessibilityAction(1, null);
        public static final AccessibilityAction ACTION_CLEAR_FOCUS = new AccessibilityAction(2, null);
        public static final AccessibilityAction ACTION_SELECT = new AccessibilityAction(4, null);
        public static final AccessibilityAction ACTION_CLEAR_SELECTION = new AccessibilityAction(8, null);
        public static final AccessibilityAction ACTION_CLICK = new AccessibilityAction(16, null);
        public static final AccessibilityAction ACTION_LONG_CLICK = new AccessibilityAction(32, null);
        public static final AccessibilityAction ACTION_ACCESSIBILITY_FOCUS = new AccessibilityAction(64, null);
        public static final AccessibilityAction ACTION_CLEAR_ACCESSIBILITY_FOCUS = new AccessibilityAction(128, null);
        public static final AccessibilityAction ACTION_NEXT_AT_MOVEMENT_GRANULARITY = new AccessibilityAction(256, null);
        public static final AccessibilityAction ACTION_PREVIOUS_AT_MOVEMENT_GRANULARITY = new AccessibilityAction(512, null);
        public static final AccessibilityAction ACTION_NEXT_HTML_ELEMENT = new AccessibilityAction(1024, null);
        public static final AccessibilityAction ACTION_PREVIOUS_HTML_ELEMENT = new AccessibilityAction(2048, null);
        public static final AccessibilityAction ACTION_SCROLL_FORWARD = new AccessibilityAction(4096, null);
        public static final AccessibilityAction ACTION_SCROLL_BACKWARD = new AccessibilityAction(8192, null);
        public static final AccessibilityAction ACTION_COPY = new AccessibilityAction(16384, null);
        public static final AccessibilityAction ACTION_PASTE = new AccessibilityAction(32768, null);
        public static final AccessibilityAction ACTION_CUT = new AccessibilityAction(65536, null);
        public static final AccessibilityAction ACTION_SET_SELECTION = new AccessibilityAction(131072, null);
        public static final AccessibilityAction ACTION_EXPAND = new AccessibilityAction(262144, null);
        public static final AccessibilityAction ACTION_COLLAPSE = new AccessibilityAction(524288, null);
        public static final AccessibilityAction ACTION_DISMISS = new AccessibilityAction(1048576, null);
        public static final AccessibilityAction ACTION_SET_TEXT = new AccessibilityAction(2097152, null);
        public static final AccessibilityAction ACTION_SHOW_ON_SCREEN = new AccessibilityAction(0x01020036, null);
        public static final AccessibilityAction ACTION_SCROLL_TO_POSITION = new AccessibilityAction(0x01020037, null);
        public static final AccessibilityAction ACTION_SCROLL_UP = new AccessibilityAction(0x01020038, null);
        public static final AccessibilityAction ACTION_SCROLL_LEFT = new AccessibilityAction(0x01020039, null);
        public static final AccessibilityAction ACTION_SCROLL_DOWN = new AccessibilityAction(0x0102003a, null);
        public static final AccessibilityAction ACTION_SCROLL_RIGHT = new AccessibilityAction(0x0102003b, null);
        public static final AccessibilityAction ACTION_CONTEXT_CLICK = new AccessibilityAction(0x0102003c, null);
        public static final AccessibilityAction ACTION_SET_PROGRESS = new AccessibilityAction(0x0102003d, null);
        public static final AccessibilityAction ACTION_MOVE_WINDOW = new AccessibilityAction(0x01020042, null);
        public static final AccessibilityAction ACTION_SHOW_TOOLTIP = new AccessibilityAction(0x01020044, null);
        public static final AccessibilityAction ACTION_HIDE_TOOLTIP = new AccessibilityAction(0x01020045, null);
        public static final AccessibilityAction ACTION_PAGE_UP = new AccessibilityAction(0x01020046, null);
        public static final AccessibilityAction ACTION_PAGE_DOWN = new AccessibilityAction(0x01020047, null);
        public static final AccessibilityAction ACTION_PAGE_LEFT = new AccessibilityAction(0x01020048, null);
        public static final AccessibilityAction ACTION_PAGE_RIGHT = new AccessibilityAction(0x01020049, null);
        public static final AccessibilityAction ACTION_PRESS_AND_HOLD = new AccessibilityAction(0x0102004a, null);
        public static final AccessibilityAction ACTION_IME_ENTER = new AccessibilityAction(0x01020054, null);

        private final int id;
        private final CharSequence label;

        public AccessibilityAction(int actionId, CharSequence label) {
            this.id = actionId;
            this.label = label;
        }

        public int getId() {
            return id;
        }

        public CharSequence getLabel() {
            return label;
        }

        @Override
        public int hashCode() {
            return id;
        }

        @Override
        public boolean equals(Object other) {
            return other instanceof AccessibilityAction && ((AccessibilityAction) other).id == id;
        }
    }

    public void setStateDescription(CharSequence stateDescription) {
    }

    public void setRoleDescription(CharSequence roleDescription) {
    }
}
