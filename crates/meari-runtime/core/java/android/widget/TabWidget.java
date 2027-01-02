/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.util.AttributeSet;
import android.view.View;

/** 탭 단추들이 가로로 늘어선 줄. */
public class TabWidget extends LinearLayout {
    private int selected = -1;

    public TabWidget(Context context) {
        this(context, null);
    }

    public TabWidget(Context context, AttributeSet attrs) {
        this(context, attrs, 0);
    }

    public TabWidget(Context context, AttributeSet attrs, int defStyle) {
        super(context, attrs);
        setOrientation(HORIZONTAL);
    }

    public int getTabCount() {
        return getChildCount();
    }

    public View getChildTabViewAt(int index) {
        return getChildAt(index);
    }

    /** 고른 탭을 표시한다: 탭 단추의 selected 상태를 바꾼다. */
    public void setCurrentTab(int index) {
        if (index < 0 || index >= getTabCount()) {
            return;
        }
        selected = index;
        for (int i = 0; i < getTabCount(); i++) {
            getChildTabViewAt(i).setSelected(i == index);
        }
    }

    public void focusCurrentTab(int index) {
        setCurrentTab(index);
    }

    public void setStripEnabled(boolean stripEnabled) {
    }

    public boolean isStripEnabled() {
        return false;
    }

    public void setDividerDrawable(int resId) {
    }

    public void setDividerDrawable(android.graphics.drawable.Drawable drawable) {
    }

    public void setLeftStripDrawable(int resId) {
    }

    public void setRightStripDrawable(int resId) {
    }
}
