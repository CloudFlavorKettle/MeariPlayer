/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.graphics.Canvas;
import android.graphics.Point;
import android.graphics.Rect;
import android.os.Bundle;
import android.os.Parcelable;
import android.util.SparseArray;
import android.view.accessibility.AccessibilityEvent;
import android.view.animation.Animation;
import java.util.ArrayList;

/**
 * 런타임이 Rust로 구현한 ViewGroup에 덧붙이는 메서드들 (ViewMore와 같은 방식). 부모가 자식에게
 * 해 주는 일(ViewParent) 가운데 메아리에 없는 것은 받기만 한다.
 */
public final class ViewGroupMore {
    static final int TAG_HIERARCHY = 0x00AE0001;
    static final int TAG_GROUP_FLAGS = 0x00AE0010;

    private ViewGroupMore() {
    }

    static final class Flags {
        int descendantFocusability = ViewGroup.FOCUS_BEFORE_DESCENDANTS;
        int layoutMode;
        boolean transitionGroup;
        boolean clipChildren = true;
        boolean clipToPadding = true;
        boolean drawingOrder;
    }

    static Flags flags(ViewGroup v) {
        Flags f = (Flags) v.getTag(TAG_GROUP_FLAGS);
        if (f == null) {
            f = new Flags();
            v.setTag(TAG_GROUP_FLAGS, f);
        }
        return f;
    }

    // ---- 자식이 붙고 떨어질 때 (런타임이 부른다) ----

    public static void childAdded(ViewGroup parent, View child) {
        parent.onViewAdded(child);
        ViewGroup.OnHierarchyChangeListener listener =
                (ViewGroup.OnHierarchyChangeListener) parent.getTag(TAG_HIERARCHY);
        if (listener != null) {
            listener.onChildViewAdded(parent, child);
        }
    }

    public static void childRemoved(ViewGroup parent, View child) {
        parent.onViewRemoved(child);
        ViewGroup.OnHierarchyChangeListener listener =
                (ViewGroup.OnHierarchyChangeListener) parent.getTag(TAG_HIERARCHY);
        if (listener != null) {
            listener.onChildViewRemoved(parent, child);
        }
    }

    public static void setOnHierarchyChangeListener(ViewGroup v, ViewGroup.OnHierarchyChangeListener listener) {
        v.setTag(TAG_HIERARCHY, listener);
    }

    public static void onViewAdded(ViewGroup v, View child) { }
    public static void onViewRemoved(ViewGroup v, View child) { }

    // ---- 자리 ----

    public static void offsetDescendantRectToMyCoords(ViewGroup v, View descendant, Rect rect) {
        offset(v, descendant, rect, true);
    }

    public static void offsetRectIntoDescendantCoords(ViewGroup v, View descendant, Rect rect) {
        offset(v, descendant, rect, false);
    }

    private static void offset(ViewGroup v, View descendant, Rect rect, boolean toMine) {
        int dx = 0;
        int dy = 0;
        View at = descendant;
        int guard = 0;
        while (at != null && at != v && guard++ < 10000) {
            dx += at.getLeft();
            dy += at.getTop();
            ViewParent parent = at.getParent();
            if (!(parent instanceof View)) {
                throw new IllegalArgumentException("parameter must be a descendant of this view");
            }
            at = (View) parent;
            dx -= at.getScrollX();
            dy -= at.getScrollY();
        }
        if (toMine) {
            rect.offset(dx, dy);
        } else {
            rect.offset(-dx, -dy);
        }
    }

    public static boolean getChildVisibleRect(ViewGroup v, View child, Rect r, Point offset) {
        return child.getGlobalVisibleRect(r, offset);
    }

    public static void updateViewLayout(ViewGroup v, View view, ViewGroup.LayoutParams params) {
        view.setLayoutParams(params);
    }

    public static int getLayoutMode(ViewGroup v) { return flags(v).layoutMode; }
    public static void setLayoutMode(ViewGroup v, int layoutMode) { flags(v).layoutMode = layoutMode; }
    public static boolean getClipChildren(ViewGroup v) { return flags(v).clipChildren; }
    public static boolean getClipToPadding(ViewGroup v) { return flags(v).clipToPadding; }
    public static boolean shouldDelayChildPressedState(ViewGroup v) { return true; }
    public static CharSequence getAccessibilityClassName(ViewGroup v) { return "android.view.ViewGroup"; }

    // ---- 그리기 ----

    public static boolean drawChild(ViewGroup v, Canvas canvas, View child, long drawingTime) {
        canvas.save();
        canvas.translate(child.getLeft() - v.getScrollX(), child.getTop() - v.getScrollY());
        child.draw(canvas);
        canvas.restore();
        return false;
    }

    public static int getChildDrawingOrder(ViewGroup v, int childCount, int i) { return i; }
    public static boolean isChildrenDrawingOrderEnabled(ViewGroup v) { return flags(v).drawingOrder; }
    public static void setChildrenDrawingOrderEnabled(ViewGroup v, boolean enabled) { flags(v).drawingOrder = enabled; }
    public static void setChildrenDrawingCacheEnabled(ViewGroup v, boolean enabled) { }
    public static void setAddStatesFromChildren(ViewGroup v, boolean addsStates) { }
    public static boolean addStatesFromChildren(ViewGroup v) { return false; }
    public static void childDrawableStateChanged(ViewGroup v, View child) { }
    public static void invalidateChild(ViewGroup v, View child, Rect dirty) { v.invalidate(); }
    public static ViewParent invalidateChildInParent(ViewGroup v, int[] location, Rect dirty) {
        v.invalidate();
        return null;
    }
    public static void requestTransparentRegion(ViewGroup v, View child) { }
    public static ViewGroupOverlay getOverlay(ViewGroup v) { return new ViewGroupOverlay(); }
    public static boolean isTransitionGroup(ViewGroup v) { return flags(v).transitionGroup; }
    public static void setTransitionGroup(ViewGroup v, boolean isTransitionGroup) { flags(v).transitionGroup = isTransitionGroup; }
    public static void setLayoutAnimationListener(ViewGroup v, Animation.AnimationListener listener) { }
    public static void scheduleLayoutAnimation(ViewGroup v) { }
    public static void startLayoutAnimation(ViewGroup v) { }

    // ---- 초점 ----

    public static int getDescendantFocusability(ViewGroup v) { return flags(v).descendantFocusability; }
    public static void setDescendantFocusability(ViewGroup v, int focusability) { flags(v).descendantFocusability = focusability; }
    public static void requestChildFocus(ViewGroup v, View child, View focused) { }
    public static void clearChildFocus(ViewGroup v, View child) { }
    public static void focusableViewAvailable(ViewGroup v, View focusable) { }
    public static View focusSearch(ViewGroup v, View focused, int direction) { return null; }
    public static boolean onRequestFocusInDescendants(ViewGroup v, int direction, Rect previouslyFocusedRect) {
        for (int i = 0; i < v.getChildCount(); i++) {
            View child = v.getChildAt(i);
            if (child.getVisibility() == View.VISIBLE && child.requestFocus(direction, previouslyFocusedRect)) {
                return true;
            }
        }
        return false;
    }
    public static boolean requestFocus(ViewGroup v, int direction, Rect previouslyFocusedRect) {
        return v.isFocusable() ? v.requestFocus() : onRequestFocusInDescendants(v, direction, previouslyFocusedRect);
    }
    public static void addFocusables(ViewGroup v, ArrayList<View> views, int direction, int focusableMode) {
        if (views == null) {
            return;
        }
        if (v.isFocusable() && v.getVisibility() == View.VISIBLE) {
            views.add(v);
        }
        for (int i = 0; i < v.getChildCount(); i++) {
            View child = v.getChildAt(i);
            if (child.getVisibility() == View.VISIBLE) {
                child.addFocusables(views, direction, focusableMode);
            }
        }
    }
    public static void addTouchables(ViewGroup v, ArrayList<View> views) {
        for (int i = 0; i < v.getChildCount(); i++) {
            View child = v.getChildAt(i);
            if (child.getVisibility() == View.VISIBLE) {
                child.addTouchables(views);
            }
        }
    }
    public static void setTouchscreenBlocksFocus(ViewGroup v, boolean blocks) { }
    public static boolean requestChildRectangleOnScreen(ViewGroup v, View child, Rect rectangle, boolean immediate) { return false; }

    // ---- 터치와 키 ----

    public static boolean onInterceptTouchEvent(ViewGroup v, MotionEvent ev) { return false; }
    public static void requestDisallowInterceptTouchEvent(ViewGroup v, boolean disallowIntercept) { }
    public static boolean dispatchTouchEvent(ViewGroup v, MotionEvent ev) { return v.onTouchEvent(ev); }
    public static boolean dispatchKeyEvent(ViewGroup v, KeyEvent event) {
        return event.getAction() == KeyEvent.ACTION_DOWN
                ? v.onKeyDown(event.getKeyCode(), event) : v.onKeyUp(event.getKeyCode(), event);
    }
    public static boolean showContextMenuForChild(ViewGroup v, View originalView) { return false; }
    public static void createContextMenu(ViewGroup v, ContextMenu menu) { }
    public static ActionMode startActionModeForChild(ViewGroup v, View originalView, ActionMode.Callback callback) { return null; }
    public static ActionMode startActionModeForChild(ViewGroup v, View originalView, ActionMode.Callback callback, int type) { return null; }

    // ---- 겹쳐 미는 것: 받기만 한다 ----

    public static boolean onStartNestedScroll(ViewGroup v, View child, View target, int nestedScrollAxes) { return false; }
    public static void onNestedScrollAccepted(ViewGroup v, View child, View target, int axes) { }
    public static void onStopNestedScroll(ViewGroup v, View child) { }
    public static void onNestedScroll(ViewGroup v, View target, int dxConsumed, int dyConsumed, int dxUnconsumed, int dyUnconsumed) { }
    public static void onNestedPreScroll(ViewGroup v, View target, int dx, int dy, int[] consumed) { }
    public static boolean onNestedFling(ViewGroup v, View target, float velocityX, float velocityY, boolean consumed) { return false; }
    public static boolean onNestedPreFling(ViewGroup v, View target, float velocityX, float velocityY) { return false; }
    public static boolean onNestedPrePerformAccessibilityAction(ViewGroup v, View target, int action, Bundle args) { return false; }
    public static int getNestedScrollAxes(ViewGroup v) { return 0; }

    // ---- 그 밖 ----

    public static void setMotionEventSplittingEnabled(ViewGroup v, boolean split) { }
    public static boolean isMotionEventSplittingEnabled(ViewGroup v) { return false; }

    public static void recomputeViewAttributes(ViewGroup v, View child) { }
    public static void childHasTransientStateChanged(ViewGroup v, View child, boolean childHasTransientState) { }
    public static void requestFitSystemWindows(ViewGroup v) { }
    public static boolean canResolveLayoutDirection(ViewGroup v) { return true; }
    public static boolean canResolveTextDirection(ViewGroup v) { return true; }
    public static boolean isTextDirectionResolved(ViewGroup v) { return true; }
    public static boolean canResolveTextAlignment(ViewGroup v) { return true; }
    public static boolean isTextAlignmentResolved(ViewGroup v) { return true; }
    public static boolean requestSendAccessibilityEvent(ViewGroup v, View child, AccessibilityEvent event) { return false; }
    public static boolean onRequestSendAccessibilityEvent(ViewGroup v, View child, AccessibilityEvent event) { return false; }
    public static void notifySubtreeAccessibilityStateChanged(ViewGroup v, View child, View source, int changeType) { }
    public static void dispatchFreezeSelfOnly(ViewGroup v, SparseArray<Parcelable> container) { }
    public static void dispatchThawSelfOnly(ViewGroup v, SparseArray<Parcelable> container) { }
}
