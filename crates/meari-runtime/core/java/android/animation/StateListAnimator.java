/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.animation;

/** 뷰의 상태(눌림 등)에 따라 도는 움직임들. 메아리는 돌리지 않는다: 담아 두기만 한다. */
public class StateListAnimator implements Cloneable {
    public StateListAnimator() {
    }

    public void addState(int[] specs, Animator animator) {
    }

    public void jumpToCurrentState() {
    }

    @Override
    public StateListAnimator clone() {
        return new StateListAnimator();
    }
}
