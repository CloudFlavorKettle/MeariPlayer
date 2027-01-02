/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

/** 밀기와 튕기기의 자리를 시간에 따라 셈하는 것. OverScroller와 같은 셈이다. */
public class Scroller extends OverScroller {
    public Scroller(android.content.Context context) {
        super(context);
    }

    public Scroller(android.content.Context context,
            android.view.animation.Interpolator interpolator) {
        super(context, interpolator);
    }

    public Scroller(android.content.Context context,
            android.view.animation.Interpolator interpolator, boolean flywheel) {
        super(context, interpolator);
    }
}
