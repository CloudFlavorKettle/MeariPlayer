/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.animation;

/** 뷰가 들어오고 나갈 때의 움직임. 메아리에는 움직임이 없어서 이름과 값만 둔다. */
public class LayoutTransition {
    public static final int CHANGE_APPEARING = 0;
    public static final int CHANGE_DISAPPEARING = 1;
    public static final int APPEARING = 2;
    public static final int DISAPPEARING = 3;
    public static final int CHANGING = 4;

    private long duration = 300;

    public void enableTransitionType(int transitionType) {
    }

    public void disableTransitionType(int transitionType) {
    }

    public boolean isTransitionTypeEnabled(int transitionType) {
        return false;
    }

    public void setDuration(long duration) {
        this.duration = duration;
    }

    public void setDuration(int transitionType, long duration) {
        this.duration = duration;
    }

    public long getDuration(int transitionType) {
        return duration;
    }

    public void setStartDelay(int transitionType, long delay) {
    }

    public void setAnimateParentHierarchy(boolean animateParentHierarchy) {
    }

    public boolean isRunning() {
        return false;
    }

    public boolean isChangingLayout() {
        return false;
    }

    private static LayoutTransition inert;

    /** 런타임이 부른다: 받기만 하는 것 하나. */
    static LayoutTransition inert() {
        if (inert == null) {
            inert = new LayoutTransition();
        }
        return inert;
    }
}
