/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.accessibility;

/** 도움 기능에 알리는 일. 메아리에는 도움 기능이 없어서 만들어지지도 전해지지도 않는다. */
public final class AccessibilityEvent {
    public static final int TYPE_VIEW_CLICKED = 1;
    public static final int TYPE_VIEW_FOCUSED = 8;
    public static final int TYPE_VIEW_TEXT_CHANGED = 16;
    public static final int TYPE_WINDOW_STATE_CHANGED = 32;
    public static final int TYPE_ANNOUNCEMENT = 0x4000;

    private int type;

    private AccessibilityEvent(int type) {
        this.type = type;
    }

    public static AccessibilityEvent obtain(int eventType) {
        return new AccessibilityEvent(eventType);
    }

    public static AccessibilityEvent obtain() {
        return new AccessibilityEvent(0);
    }

    public int getEventType() {
        return type;
    }

    public void setEventType(int eventType) {
        type = eventType;
    }

    public java.util.List<CharSequence> getText() {
        return new java.util.ArrayList<CharSequence>();
    }

    public void setClassName(CharSequence className) {
    }

    public void setPackageName(CharSequence packageName) {
    }

    public void setContentDescription(CharSequence description) {
    }

    public void recycle() {
    }
}
