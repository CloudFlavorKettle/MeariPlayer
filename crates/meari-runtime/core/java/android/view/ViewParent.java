/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.graphics.Rect;
import android.os.Bundle;
import android.view.accessibility.AccessibilityEvent;

/** 뷰의 부모가 자식에게 해 주는 일들. 자식을 담는 뷰(ViewGroup)가 이것이다. */
public interface ViewParent {
    void requestLayout();

    boolean isLayoutRequested();

    void requestTransparentRegion(View child);

    void invalidateChild(View child, Rect r);

    ViewParent invalidateChildInParent(int[] location, Rect r);

    ViewParent getParent();

    void requestChildFocus(View child, View focused);

    void recomputeViewAttributes(View child);

    void clearChildFocus(View child);

    boolean getChildVisibleRect(View child, Rect r, android.graphics.Point offset);

    View focusSearch(View v, int direction);

    void bringChildToFront(View child);

    void focusableViewAvailable(View v);

    boolean showContextMenuForChild(View originalView);

    void createContextMenu(ContextMenu menu);

    ActionMode startActionModeForChild(View originalView, ActionMode.Callback callback);

    ActionMode startActionModeForChild(View originalView, ActionMode.Callback callback, int type);

    void childDrawableStateChanged(View child);

    void requestDisallowInterceptTouchEvent(boolean disallowIntercept);

    boolean requestChildRectangleOnScreen(View child, Rect rectangle, boolean immediate);

    boolean requestSendAccessibilityEvent(View child, AccessibilityEvent event);

    void childHasTransientStateChanged(View child, boolean hasTransientState);

    void requestFitSystemWindows();

    ViewParent getParentForAccessibility();

    void notifySubtreeAccessibilityStateChanged(View child, View source, int changeType);

    boolean canResolveLayoutDirection();

    boolean isLayoutDirectionResolved();

    int getLayoutDirection();

    boolean canResolveTextDirection();

    boolean isTextDirectionResolved();

    int getTextDirection();

    boolean canResolveTextAlignment();

    boolean isTextAlignmentResolved();

    int getTextAlignment();

    boolean onStartNestedScroll(View child, View target, int nestedScrollAxes);

    void onNestedScrollAccepted(View child, View target, int nestedScrollAxes);

    void onStopNestedScroll(View target);

    void onNestedScroll(View target, int dxConsumed, int dyConsumed, int dxUnconsumed,
            int dyUnconsumed);

    void onNestedPreScroll(View target, int dx, int dy, int[] consumed);

    boolean onNestedFling(View target, float velocityX, float velocityY, boolean consumed);

    boolean onNestedPreFling(View target, float velocityX, float velocityY);

    boolean onNestedPrePerformAccessibilityAction(View target, int action, Bundle arguments);
}
