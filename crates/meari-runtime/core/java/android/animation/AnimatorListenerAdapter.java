/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.animation;

/** 듣는 이의 빈 구현. 앱이 필요한 것만 재정의한다. */
public abstract class AnimatorListenerAdapter
        implements Animator.AnimatorListener, Animator.AnimatorPauseListener {
    public void onAnimationCancel(Animator animation) {
    }

    public void onAnimationEnd(Animator animation) {
    }

    public void onAnimationRepeat(Animator animation) {
    }

    public void onAnimationStart(Animator animation) {
    }

    public void onAnimationPause(Animator animation) {
    }

    public void onAnimationResume(Animator animation) {
    }
}
