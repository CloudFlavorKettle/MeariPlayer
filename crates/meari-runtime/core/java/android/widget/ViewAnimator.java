/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.view.View;
import android.view.ViewGroup;
import android.view.animation.Animation;

/** 자식 가운데 하나만 보여 주는 틀. 바꿀 때의 움직임은 없다: 바로 바뀐다. */
public class ViewAnimator extends FrameLayout {
    int which;
    private Animation in;
    private Animation out;

    public ViewAnimator(android.content.Context context) {
        super(context);
    }

    public ViewAnimator(android.content.Context context, android.util.AttributeSet attrs) {
        super(context, attrs);
    }

    /** 지금 차례의 자식만 보이게 한다. */
    void apply() {
        int count = getChildCount();
        if (count == 0) {
            which = 0;
            return;
        }
        if (which >= count) {
            which = 0;
        } else if (which < 0) {
            which = count - 1;
        }
        for (int i = 0; i < count; i++) {
            getChildAt(i).setVisibility(i == which ? View.VISIBLE : View.GONE);
        }
    }

    protected void onFinishInflate() {
        super.onFinishInflate();
        apply();
    }

    public void setDisplayedChild(int whichChild) {
        which = whichChild;
        apply();
    }

    public int getDisplayedChild() {
        return which;
    }

    public void showNext() {
        setDisplayedChild(which + 1);
    }

    public void showPrevious() {
        setDisplayedChild(which - 1);
    }

    public View getCurrentView() {
        return getChildAt(which);
    }

    public void addView(View child) {
        super.addView(child);
        apply();
    }

    public void addView(View child, int index) {
        super.addView(child, index);
        apply();
    }

    public void addView(View child, ViewGroup.LayoutParams params) {
        super.addView(child, params);
        apply();
    }

    public void addView(View child, int index, ViewGroup.LayoutParams params) {
        super.addView(child, index, params);
        if (index >= 0 && which >= index && getChildCount() > 1) {
            which++;
        }
        apply();
    }

    public void removeAllViews() {
        super.removeAllViews();
        which = 0;
    }

    public void removeView(View view) {
        super.removeView(view);
        apply();
    }

    public void removeViewAt(int index) {
        super.removeViewAt(index);
        apply();
    }

    public Animation getInAnimation() {
        return in;
    }

    public void setInAnimation(Animation inAnimation) {
        in = inAnimation;
    }

    public Animation getOutAnimation() {
        return out;
    }

    public void setOutAnimation(Animation outAnimation) {
        out = outAnimation;
    }

    public void setInAnimation(android.content.Context context, int resourceID) {
    }

    public void setOutAnimation(android.content.Context context, int resourceID) {
    }

    public void setAnimateFirstView(boolean animate) {
    }
}
