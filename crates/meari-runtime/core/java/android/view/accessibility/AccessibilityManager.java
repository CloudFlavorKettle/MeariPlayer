/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.accessibility;

import java.util.Collections;
import java.util.List;

/** 도움 기능(화면 읽어 주기 등)의 상태. 메아리에는 도움 기능이 없어 언제나 꺼져 있다. */
public final class AccessibilityManager {
    public interface AccessibilityStateChangeListener {
        void onAccessibilityStateChanged(boolean enabled);
    }

    public interface TouchExplorationStateChangeListener {
        void onTouchExplorationStateChanged(boolean enabled);
    }

    public boolean isEnabled() {
        return false;
    }

    public boolean isTouchExplorationEnabled() {
        return false;
    }

    public void sendAccessibilityEvent(AccessibilityEvent event) {
    }

    public void interrupt() {
    }

    public List getEnabledAccessibilityServiceList(int feedbackTypeFlags) {
        return Collections.emptyList();
    }

    public List getInstalledAccessibilityServiceList() {
        return Collections.emptyList();
    }

    public boolean addAccessibilityStateChangeListener(AccessibilityStateChangeListener l) {
        return true;
    }

    public boolean removeAccessibilityStateChangeListener(AccessibilityStateChangeListener l) {
        return true;
    }

    public boolean addTouchExplorationStateChangeListener(TouchExplorationStateChangeListener l) {
        return true;
    }

    public boolean removeTouchExplorationStateChangeListener(
            TouchExplorationStateChangeListener l) {
        return true;
    }

    public int getRecommendedTimeoutMillis(int originalTimeout, int uiContentFlags) {
        return originalTimeout;
    }
}
