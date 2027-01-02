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

    public void setStateDescription(CharSequence stateDescription) {
    }

    public void setRoleDescription(CharSequence roleDescription) {
    }
}
