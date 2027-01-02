/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import java.util.ArrayList;

/**
 * 화면이 자리를 잡았을 때와 그려지기 직전에 알려 달라고 맡겨 두는 곳.
 *
 * 폰에서는 창 하나에 하나지만, 메아리에서는 뷰마다 하나씩이다. 런타임은 화면을 그릴 때마다
 * 그 화면에 붙어 있는 뷰들의 것을 차례로 부른다 ({@link #dispatch}). 자리 잡았다는 알림은
 * 이 뷰의 자리나 크기가 바뀌었을 때, 그리고 알려 달라고 한 뒤 처음 그릴 때 간다. 화면에
 * 붙지 않은 뷰의 것은 불리지 않는다.
 */
public final class ViewTreeObserver {
    public interface OnGlobalLayoutListener {
        void onGlobalLayout();
    }

    public interface OnPreDrawListener {
        /** false를 돌려주면 폰에서는 이번 그리기를 건너뛴다. 메아리는 그대로 그린다. */
        boolean onPreDraw();
    }

    public interface OnDrawListener {
        void onDraw();
    }

    public interface OnScrollChangedListener {
        void onScrollChanged();
    }

    public interface OnGlobalFocusChangeListener {
        void onGlobalFocusChanged(View oldFocus, View newFocus);
    }

    public interface OnTouchModeChangeListener {
        void onTouchModeChanged(boolean isInTouchMode);
    }

    public interface OnWindowFocusChangeListener {
        void onWindowFocusChanged(boolean hasFocus);
    }

    private final View view;
    private final ArrayList<OnGlobalLayoutListener> layout = new ArrayList<OnGlobalLayoutListener>();
    private final ArrayList<OnPreDrawListener> preDraw = new ArrayList<OnPreDrawListener>();
    private final ArrayList<OnDrawListener> draw = new ArrayList<OnDrawListener>();
    /** 알려 달라고 한 뒤 아직 한 번도 알리지 않았다. */
    private boolean layoutOwed;
    private int left = -1;
    private int top = -1;
    private int width = -1;
    private int height = -1;

    private ViewTreeObserver(View view) {
        this.view = view;
    }

    /** 런타임이 부른다 (`View.getViewTreeObserver`가 처음 불렸을 때). */
    public static ViewTreeObserver make(View view) {
        return new ViewTreeObserver(view);
    }

    /**
     * 런타임이 부른다: 화면이 자리를 잡았고 이제 그린다. 알린 것이 있으면 true (앱이 화면을
     * 고쳤을 수 있으니 런타임이 자리를 다시 잡는다).
     */
    public boolean dispatch() {
        boolean told = false;
        int[] at = new int[2];
        view.getLocationOnScreen(at);
        boolean moved = at[0] != left || at[1] != top || view.getWidth() != width
                || view.getHeight() != height;
        left = at[0];
        top = at[1];
        width = view.getWidth();
        height = view.getHeight();
        if (!layout.isEmpty() && (moved || layoutOwed)) {
            layoutOwed = false;
            // 알림을 받은 쪽이 자기를 빼는 일이 흔하므로 베낀 목록으로 돈다.
            Object[] listeners = layout.toArray();
            for (int i = 0; i < listeners.length; i++) {
                ((OnGlobalLayoutListener) listeners[i]).onGlobalLayout();
            }
            told = true;
        }
        if (!preDraw.isEmpty()) {
            Object[] listeners = preDraw.toArray();
            for (int i = 0; i < listeners.length; i++) {
                ((OnPreDrawListener) listeners[i]).onPreDraw();
            }
            told = true;
        }
        if (!draw.isEmpty()) {
            Object[] listeners = draw.toArray();
            for (int i = 0; i < listeners.length; i++) {
                ((OnDrawListener) listeners[i]).onDraw();
            }
        }
        return told;
    }

    public boolean isAlive() {
        return true;
    }

    public void addOnGlobalLayoutListener(OnGlobalLayoutListener listener) {
        layout.add(listener);
        layoutOwed = true;
    }

    public void removeOnGlobalLayoutListener(OnGlobalLayoutListener victim) {
        layout.remove(victim);
    }

    public void removeGlobalOnLayoutListener(OnGlobalLayoutListener victim) {
        layout.remove(victim);
    }

    public void addOnPreDrawListener(OnPreDrawListener listener) {
        preDraw.add(listener);
    }

    public void removeOnPreDrawListener(OnPreDrawListener victim) {
        preDraw.remove(victim);
    }

    public void addOnDrawListener(OnDrawListener listener) {
        draw.add(listener);
    }

    public void removeOnDrawListener(OnDrawListener victim) {
        draw.remove(victim);
    }

    // 아래 알림들은 받아 두기만 하고 보내지 않는다.

    public void addOnScrollChangedListener(OnScrollChangedListener listener) {
        dev.meari.android.Host.notice("ViewTreeObserver.addOnScrollChangedListener");
    }

    public void removeOnScrollChangedListener(OnScrollChangedListener victim) {
    }

    public void addOnGlobalFocusChangeListener(OnGlobalFocusChangeListener listener) {
        dev.meari.android.Host.notice("ViewTreeObserver.addOnGlobalFocusChangeListener");
    }

    public void removeOnGlobalFocusChangeListener(OnGlobalFocusChangeListener victim) {
    }

    public void addOnTouchModeChangeListener(OnTouchModeChangeListener listener) {
        dev.meari.android.Host.notice("ViewTreeObserver.addOnTouchModeChangeListener");
    }

    public void removeOnTouchModeChangeListener(OnTouchModeChangeListener victim) {
    }

    public void addOnWindowFocusChangeListener(OnWindowFocusChangeListener listener) {
        dev.meari.android.Host.notice("ViewTreeObserver.addOnWindowFocusChangeListener");
    }

    public void removeOnWindowFocusChangeListener(OnWindowFocusChangeListener victim) {
    }
}
