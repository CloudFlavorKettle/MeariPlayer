/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.view.View;

/** 뷰 둘을 번갈아 보여 주는 틀. */
public class ViewSwitcher extends ViewAnimator {
    public interface ViewFactory {
        View makeView();
    }

    private ViewFactory factory;

    public ViewSwitcher(android.content.Context context) {
        super(context);
    }

    public ViewSwitcher(android.content.Context context, android.util.AttributeSet attrs) {
        super(context, attrs);
    }

    public View getNextView() {
        return getChildAt(which == 0 ? 1 : 0);
    }

    /** 공장이 만든 뷰 둘을 넣는다. */
    public void setFactory(ViewFactory factory) {
        this.factory = factory;
        for (int i = 0; i < 2; i++) {
            View child = factory.makeView();
            addView(child, new FrameLayout.LayoutParams(
                    FrameLayout.LayoutParams.MATCH_PARENT, FrameLayout.LayoutParams.WRAP_CONTENT));
        }
    }

    public void reset() {
    }
}
