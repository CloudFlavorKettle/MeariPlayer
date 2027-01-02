/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.content.ClipData;
import android.content.res.Configuration;
import android.graphics.Canvas;
import android.graphics.Matrix;
import android.graphics.Paint;
import android.graphics.Point;
import android.graphics.Rect;
import android.graphics.drawable.Drawable;
import android.os.Bundle;
import android.os.IBinder;
import android.util.SparseArray;
import android.view.accessibility.AccessibilityEvent;
import android.view.accessibility.AccessibilityNodeInfo;
import android.view.accessibility.AccessibilityNodeProvider;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import java.util.ArrayList;

/**
 * 런타임이 Rust로 구현한 View에 덧붙이는 메서드들. public static 메서드의 첫 인자가 그 뷰다
 * (런타임의 `graft`가 View의 메서드로 붙인다). 하는 일이 적거나 없는 것들을 여기에 둔다:
 * 메아리에 없는 것(도움 기능, 겹쳐 미는 것, 끌어다 놓기, 그림자)은 받기만 하고 폰에서 그 기능이
 * 꺼져 있을 때처럼 답한다.
 */
public final class ViewMore {
    // 뷰에 달아 두는 것들의 번호 (런타임의 android/mod.rs와 같다).
    static final int TAG_LAYOUT_WATCH = 0x00AE0003;
    static final int TAG_ATTACH = 0x00AE0004;
    static final int TAG_FLAGS = 0x00AE0005;
    static final int TAG_OUTLINE = 0x00AE0006;
    static final int TAG_CLIP = 0x00AE0007;
    static final int TAG_TRANSITION_NAME = 0x00AE0008;
    static final int TAG_ANIMATOR = 0x00AE0009;
    static final int TAG_TOUCH_DELEGATE = 0x00AE000A;

    private ViewMore() {
    }

    /** 참·거짓 값 여러 개를 뷰 하나에 담아 두는 것. */
    static final class Flags {
        boolean activated;
        boolean hovered;
        boolean nestedScrolling;
        boolean transientState;
        boolean scrollContainer;
        boolean duplicateParentState;
        boolean longClickable;
        int scrollIndicators;
        int labelFor = -1;
        int liveRegion;
        int nextFocusForward = -1;
    }

    static Flags flags(View v) {
        Flags f = (Flags) v.getTag(TAG_FLAGS);
        if (f == null) {
            f = new Flags();
            v.setTag(TAG_FLAGS, f);
        }
        return f;
    }

    // ---- 화면에 붙고 떨어지기 (런타임이 부른다) ----

    public static void attached(View v) {
        v.onAttachedToWindow();
        ArrayList list = (ArrayList) v.getTag(TAG_ATTACH);
        if (list != null) {
            Object[] all = list.toArray();
            for (int i = 0; i < all.length; i++) {
                ((View.OnAttachStateChangeListener) all[i]).onViewAttachedToWindow(v);
            }
        }
    }

    public static void detached(View v) {
        v.onDetachedFromWindow();
        ArrayList list = (ArrayList) v.getTag(TAG_ATTACH);
        if (list != null) {
            Object[] all = list.toArray();
            for (int i = 0; i < all.length; i++) {
                ((View.OnAttachStateChangeListener) all[i]).onViewDetachedFromWindow(v);
            }
        }
    }

    public static void addOnAttachStateChangeListener(View v, View.OnAttachStateChangeListener l) {
        ArrayList list = (ArrayList) v.getTag(TAG_ATTACH);
        if (list == null) {
            list = new ArrayList();
            v.setTag(TAG_ATTACH, list);
        }
        list.add(l);
    }

    public static void removeOnAttachStateChangeListener(View v, View.OnAttachStateChangeListener l) {
        ArrayList list = (ArrayList) v.getTag(TAG_ATTACH);
        if (list != null) {
            list.remove(l);
        }
    }

    public static void onAttachedToWindow(View v) {
    }

    public static void onDetachedFromWindow(View v) {
    }

    // ---- 자리가 바뀔 때 알리기 ----

    /** 뷰 하나의 자리를 지켜보는 것. 화면을 놓을 때마다 런타임이 check()를 부른다. */
    static final class LayoutWatch {
        final View view;
        final ArrayList<View.OnLayoutChangeListener> listeners =
                new ArrayList<View.OnLayoutChangeListener>();
        int left;
        int top;
        int right;
        int bottom;
        boolean known;

        LayoutWatch(View view) {
            this.view = view;
        }

        public void check() {
            int l = view.getLeft();
            int t = view.getTop();
            int r = view.getRight();
            int b = view.getBottom();
            if (known && l == left && t == top && r == right && b == bottom) {
                return;
            }
            int ol = left;
            int ot = top;
            int or = right;
            int ob = bottom;
            left = l;
            top = t;
            right = r;
            bottom = b;
            known = true;
            Object[] all = listeners.toArray();
            for (int i = 0; i < all.length; i++) {
                ((View.OnLayoutChangeListener) all[i]).onLayoutChange(view, l, t, r, b, ol, ot, or, ob);
            }
        }
    }

    public static void addOnLayoutChangeListener(View v, View.OnLayoutChangeListener listener) {
        LayoutWatch watch = (LayoutWatch) v.getTag(TAG_LAYOUT_WATCH);
        if (watch == null) {
            watch = new LayoutWatch(v);
            v.setTag(TAG_LAYOUT_WATCH, watch);
        }
        if (!watch.listeners.contains(listener)) {
            watch.listeners.add(listener);
        }
    }

    public static void removeOnLayoutChangeListener(View v, View.OnLayoutChangeListener listener) {
        LayoutWatch watch = (LayoutWatch) v.getTag(TAG_LAYOUT_WATCH);
        if (watch != null) {
            watch.listeners.remove(listener);
        }
    }

    // ---- 자리 묻기 ----

    public static void getDrawingRect(View v, Rect outRect) {
        outRect.set(v.getScrollX(), v.getScrollY(), v.getScrollX() + v.getWidth(),
                v.getScrollY() + v.getHeight());
    }

    public static void getHitRect(View v, Rect outRect) {
        outRect.set(v.getLeft(), v.getTop(), v.getRight(), v.getBottom());
    }

    public static void getFocusedRect(View v, Rect r) {
        getDrawingRect(v, r);
    }

    public static boolean getGlobalVisibleRect(View v, Rect r, Point globalOffset) {
        int[] at = new int[2];
        v.getLocationOnScreen(at);
        r.set(at[0], at[1], at[0] + v.getWidth(), at[1] + v.getHeight());
        if (globalOffset != null) {
            globalOffset.set(at[0] - v.getScrollX(), at[1] - v.getScrollY());
        }
        return v.getWidth() > 0 && v.getHeight() > 0 && v.isShown();
    }

    public static boolean getGlobalVisibleRect(View v, Rect r) {
        return getGlobalVisibleRect(v, r, null);
    }

    public static boolean getLocalVisibleRect(View v, Rect r) {
        r.set(0, 0, v.getWidth(), v.getHeight());
        return v.getWidth() > 0 && v.getHeight() > 0 && v.isShown();
    }

    /** 창에서 앱이 쓸 수 있는 곳: 메아리의 앱 창 전체다. */
    public static void getWindowVisibleDisplayFrame(View v, Rect outRect) {
        android.util.DisplayMetrics metrics = v.getResources().getDisplayMetrics();
        outRect.set(0, 0, metrics.widthPixels, metrics.heightPixels);
    }

    public static Matrix getMatrix(View v) {
        Matrix m = new Matrix();
        float px = v.getPivotX();
        float py = v.getPivotY();
        m.postScale(v.getScaleX(), v.getScaleY(), px, py);
        m.postRotate(v.getRotation(), px, py);
        m.postTranslate(v.getTranslationX(), v.getTranslationY());
        return m;
    }

    public static void setLeft(View v, int left) {
        v.layout(left, v.getTop(), v.getRight(), v.getBottom());
    }

    public static void setTop(View v, int top) {
        v.layout(v.getLeft(), top, v.getRight(), v.getBottom());
    }

    public static void setRight(View v, int right) {
        v.layout(v.getLeft(), v.getTop(), right, v.getBottom());
    }

    public static void setBottom(View v, int bottom) {
        v.layout(v.getLeft(), v.getTop(), v.getRight(), bottom);
    }

    public static Rect getClipBounds(View v) {
        Rect clip = (Rect) v.getTag(TAG_CLIP);
        return clip == null ? null : new Rect(clip);
    }

    /** 뷰를 이 네모로 잘라 그리라는 것. 기억만 한다. */
    public static void setClipBounds(View v, Rect clipBounds) {
        v.setTag(TAG_CLIP, clipBounds == null ? null : new Rect(clipBounds));
        v.invalidate();
    }

    // ---- 미는 것 ----

    public static boolean canScrollVertically(View v, int direction) {
        int offset = v.computeVerticalScrollOffset();
        int range = v.computeVerticalScrollRange() - v.computeVerticalScrollExtent();
        if (range == 0) {
            return false;
        }
        return direction < 0 ? offset > 0 : offset < range - 1;
    }

    public static boolean canScrollHorizontally(View v, int direction) {
        int offset = v.computeHorizontalScrollOffset();
        int range = v.computeHorizontalScrollRange() - v.computeHorizontalScrollExtent();
        if (range == 0) {
            return false;
        }
        return direction < 0 ? offset > 0 : offset < range - 1;
    }

    public static int computeHorizontalScrollRange(View v) { return v.getWidth(); }
    public static int computeHorizontalScrollOffset(View v) { return v.getScrollX(); }
    public static int computeHorizontalScrollExtent(View v) { return v.getWidth(); }
    public static int computeVerticalScrollRange(View v) { return v.getHeight(); }
    public static int computeVerticalScrollOffset(View v) { return v.getScrollY(); }
    public static int computeVerticalScrollExtent(View v) { return v.getHeight(); }
    public static boolean awakenScrollBars(View v) { return false; }
    public static boolean isVerticalScrollBarEnabled(View v) { return false; }
    public static boolean isHorizontalScrollBarEnabled(View v) { return false; }
    public static int getVerticalFadingEdgeLength(View v) { return 0; }
    public static int getHorizontalFadingEdgeLength(View v) { return 0; }
    public static void setScrollContainer(View v, boolean isScrollContainer) { flags(v).scrollContainer = isScrollContainer; }
    public static void setScrollIndicators(View v, int indicators) { flags(v).scrollIndicators = indicators; }
    public static void setScrollIndicators(View v, int indicators, int mask) {
        Flags f = flags(v);
        f.scrollIndicators = (f.scrollIndicators & ~mask) | (indicators & mask);
    }
    public static int getScrollIndicators(View v) { return flags(v).scrollIndicators; }

    // 겹쳐 미는 것(nested scrolling): 메아리의 미는 뷰들은 이것을 쓰지 않는다. 받아 줄 부모가
    // 없다고 답한다.
    public static void setNestedScrollingEnabled(View v, boolean enabled) { flags(v).nestedScrolling = enabled; }
    public static boolean isNestedScrollingEnabled(View v) { return flags(v).nestedScrolling; }
    public static boolean startNestedScroll(View v, int axes) { return false; }
    public static void stopNestedScroll(View v) { }
    public static boolean hasNestedScrollingParent(View v) { return false; }
    public static boolean dispatchNestedScroll(View v, int dxConsumed, int dyConsumed, int dxUnconsumed, int dyUnconsumed, int[] offsetInWindow) { return false; }
    public static boolean dispatchNestedPreScroll(View v, int dx, int dy, int[] consumed, int[] offsetInWindow) { return false; }
    public static boolean dispatchNestedFling(View v, float velocityX, float velocityY, boolean consumed) { return false; }
    public static boolean dispatchNestedPreFling(View v, float velocityX, float velocityY) { return false; }

    // ---- 초점과 키 ----

    public static boolean requestFocus(View v, int direction) { return v.requestFocus(); }
    public static boolean requestFocus(View v, int direction, Rect previouslyFocusedRect) { return v.requestFocus(); }
    public static boolean isFocusableInTouchMode(View v) { return v.isFocusable(); }
    public static boolean isInTouchMode(View v) { return true; }
    public static View.OnFocusChangeListener getOnFocusChangeListener(View v) { return null; }
    public static void onFocusChanged(View v, boolean gainFocus, int direction, Rect previouslyFocusedRect) { }
    public static void setNextFocusForwardId(View v, int id) { flags(v).nextFocusForward = id; }
    public static void addFocusables(View v, ArrayList<View> views, int direction, int focusableMode) {
        if (views != null && v.isFocusable() && v.getVisibility() == View.VISIBLE) {
            views.add(v);
        }
    }
    public static ArrayList<View> getFocusables(View v, int direction) {
        ArrayList<View> out = new ArrayList<View>();
        v.addFocusables(out, direction, 0);
        return out;
    }
    public static void addTouchables(View v, ArrayList<View> views) {
        if (v.isClickable() && v.isEnabled()) {
            views.add(v);
        }
    }
    public static KeyEvent.DispatcherState getKeyDispatcherState(View v) { return KeyEvent.DispatcherState.SHARED; }
    public static boolean dispatchKeyEvent(View v, KeyEvent event) {
        return event.getAction() == KeyEvent.ACTION_DOWN
                ? v.onKeyDown(event.getKeyCode(), event) : v.onKeyUp(event.getKeyCode(), event);
    }
    public static boolean dispatchKeyShortcutEvent(View v, KeyEvent event) { return false; }
    public static boolean onKeyPreIme(View v, int keyCode, KeyEvent event) { return false; }
    public static boolean onCheckIsTextEditor(View v) { return false; }
    public static InputConnection onCreateInputConnection(View v, EditorInfo outAttrs) { return null; }

    // ---- 터치 ----

    public static boolean dispatchTouchEvent(View v, MotionEvent event) { return v.onTouchEvent(event); }
    public static boolean dispatchGenericMotionEvent(View v, MotionEvent event) { return false; }
    public static boolean dispatchHoverEvent(View v, MotionEvent event) { return false; }
    public static boolean onHoverEvent(View v, MotionEvent event) { return false; }
    public static boolean isHovered(View v) { return flags(v).hovered; }
    public static boolean onDragEvent(View v, DragEvent event) { return false; }
    public static boolean startDrag(View v, ClipData data, View.DragShadowBuilder shadowBuilder, Object myLocalState, int flags) {
        dev.meari.android.Host.notice("View.startDrag (끌어다 놓기 없음)");
        return false;
    }
    public static void cancelLongPress(View v) { }
    public static boolean isLongClickable(View v) { return flags(v).longClickable; }
    public static boolean performLongClick(View v) { return false; }
    public static void setTouchDelegate(View v, TouchDelegate delegate) { v.setTag(TAG_TOUCH_DELEGATE, delegate); }
    public static TouchDelegate getTouchDelegate(View v) { return (TouchDelegate) v.getTag(TAG_TOUCH_DELEGATE); }
    public static void setFilterTouchesWhenObscured(View v, boolean enabled) { }
    public static void drawableHotspotChanged(View v, float x, float y) { }
    public static void playSoundEffect(View v, int soundConstant) { }

    // ---- 상태 ----

    public static void setActivated(View v, boolean activated) {
        Flags f = flags(v);
        if (f.activated != activated) {
            f.activated = activated;
            v.refreshDrawableState();
            v.invalidate();
        }
    }
    public static boolean isActivated(View v) { return flags(v).activated; }
    public static boolean hasTransientState(View v) { return flags(v).transientState; }
    public static void setHasTransientState(View v, boolean hasTransientState) { flags(v).transientState = hasTransientState; }
    public static boolean isDuplicateParentStateEnabled(View v) { return flags(v).duplicateParentState; }
    public static int[] onCreateDrawableState(View v, int extraSpace) {
        int[] now = v.getDrawableState();
        int[] out = new int[now.length + extraSpace];
        System.arraycopy(now, 0, out, 0, now.length);
        return out;
    }
    public static int[] mergeDrawableStates(int[] baseState, int[] additionalState) {
        int i = baseState.length - 1;
        while (i >= 0 && baseState[i] == 0) {
            i--;
        }
        System.arraycopy(additionalState, 0, baseState, i + 1, additionalState.length);
        return baseState;
    }
    public static boolean verifyDrawable(View v, Drawable who) { return who == v.getBackground(); }
    public static void invalidateDrawable(View v, Drawable drawable) { v.invalidate(); }
    public static void unscheduleDrawable(View v, Drawable who) { }
    public static void scheduleDrawable(View v, Drawable who, Runnable what, long when) {
        v.postDelayed(what, Math.max(0, when - android.os.SystemClock.uptimeMillis()));
    }
    public static void unscheduleDrawable(View v, Drawable who, Runnable what) {
        v.removeCallbacks(what);
    }
    public static void onVisibilityChanged(View v, View changedView, int visibility) { }
    public static void onWindowVisibilityChanged(View v, int visibility) { }
    public static void onWindowFocusChanged(View v, boolean hasWindowFocus) { }
    public static void onWindowSystemUiVisibilityChanged(View v, int visible) { }
    public static void onConfigurationChanged(View v, Configuration newConfig) { }
    public static void dispatchConfigurationChanged(View v, Configuration newConfig) { v.onConfigurationChanged(newConfig); }
    public static void onRtlPropertiesChanged(View v, int layoutDirection) { }
    public static void onStartTemporaryDetach(View v) { }
    public static void onFinishTemporaryDetach(View v) { }
    public static void onAnimationStart(View v) { }
    public static void onAnimationEnd(View v) { }
    public static boolean fitSystemWindows(View v, Rect insets) { return false; }
    public static void dispatchRestoreInstanceState(View v, SparseArray<android.os.Parcelable> container) { }
    public static void dispatchSaveInstanceState(View v, SparseArray<android.os.Parcelable> container) { }

    // ---- 그리기 ----

    /** 뷰를 이 캔버스에 그린다: 바탕과, 스스로 그리는 뷰의 onDraw. 기본 뷰의 글자와 자식은 담기지 않는다. */
    public static void draw(View v, Canvas canvas) {
        Drawable background = v.getBackground();
        if (background != null) {
            background.setBounds(0, 0, v.getWidth(), v.getHeight());
            background.draw(canvas);
        }
        v.onDraw(canvas);
        v.dispatchDraw(canvas);
    }
    public static boolean hasOverlappingRendering(View v) { return true; }
    public static boolean isOpaque(View v) { return false; }
    public static boolean willNotDraw(View v) { return false; }
    public static boolean isHardwareAccelerated(View v) { return false; }
    public static boolean isDrawingCacheEnabled(View v) { return false; }
    public static long getDrawingTime(View v) { return android.os.SystemClock.uptimeMillis(); }
    public static void setLayerPaint(View v, Paint paint) { }
    public static void setZ(View v, float z) { }
    public static float getZ(View v) { return 0f; }
    public static void setOutlineProvider(View v, ViewOutlineProvider provider) { v.setTag(TAG_OUTLINE, provider); }
    public static ViewOutlineProvider getOutlineProvider(View v) {
        ViewOutlineProvider provider = (ViewOutlineProvider) v.getTag(TAG_OUTLINE);
        return provider;
    }
    public static void invalidateOutline(View v) { }
    public static void setClipToOutline(View v, boolean clipToOutline) { }
    public static boolean getClipToOutline(View v) { return false; }
    public static ViewOverlay getOverlay(View v) { return new ViewOverlay(); }
    public static void postInvalidate(View v, int left, int top, int right, int bottom) { v.postInvalidate(); }
    public static void postInvalidateDelayed(View v, long delayMilliseconds) { v.postInvalidate(); }
    public static void postInvalidateOnAnimation(View v, int left, int top, int right, int bottom) { v.postInvalidate(); }
    public static android.animation.StateListAnimator getStateListAnimator(View v) { return (android.animation.StateListAnimator) v.getTag(TAG_ANIMATOR); }
    public static void setStateListAnimator(View v, android.animation.StateListAnimator animator) { v.setTag(TAG_ANIMATOR, animator); }
    public static String getTransitionName(View v) { return (String) v.getTag(TAG_TRANSITION_NAME); }
    public static void setTransitionName(View v, String transitionName) { v.setTag(TAG_TRANSITION_NAME, transitionName); }

    // ---- 글의 방향: 메아리는 왼쪽에서 오른쪽으로만 놓는다 ----

    public static boolean isPaddingRelative(View v) { return false; }
    public static boolean isLayoutDirectionResolved(View v) { return true; }
    public static int getTextDirection(View v) { return 1; }
    public static int getTextAlignment(View v) { return 1; }

    // ---- 도움 기능(접근성): 꺼져 있다 ----

    public static void sendAccessibilityEvent(View v, int eventType) { }
    public static void sendAccessibilityEventUnchecked(View v, AccessibilityEvent event) { }
    public static void announceForAccessibility(View v, CharSequence text) { }
    public static boolean dispatchPopulateAccessibilityEvent(View v, AccessibilityEvent event) { return false; }
    public static void onPopulateAccessibilityEvent(View v, AccessibilityEvent event) { }
    public static void onInitializeAccessibilityEvent(View v, AccessibilityEvent event) { }
    public static void onInitializeAccessibilityNodeInfo(View v, AccessibilityNodeInfo info) { }
    public static AccessibilityNodeInfo createAccessibilityNodeInfo(View v) { return new AccessibilityNodeInfo(); }
    public static AccessibilityNodeProvider getAccessibilityNodeProvider(View v) { return null; }
    public static boolean performAccessibilityAction(View v, int action, Bundle arguments) { return false; }
    public static boolean isImportantForAccessibility(View v) { return false; }
    public static boolean isAccessibilityFocused(View v) { return false; }
    public static ViewParent getParentForAccessibility(View v) { return v.getParent(); }
    public static int getAccessibilityLiveRegion(View v) { return flags(v).liveRegion; }
    public static void setAccessibilityLiveRegion(View v, int mode) { flags(v).liveRegion = mode; }
    public static void setLabelFor(View v, int id) { flags(v).labelFor = id; }
    public static int getLabelFor(View v) { return flags(v).labelFor; }
    public static void findViewsWithText(View v, ArrayList<View> outViews, CharSequence searched, int flags) { }

    // ---- 창 ----

    public static IBinder getApplicationWindowToken(View v) { return v.getWindowToken(); }
    public static WindowId getWindowId(View v) { return WindowId.ONLY; }
    public static boolean requestRectangleOnScreen(View v, Rect rectangle) { return false; }
    public static boolean requestRectangleOnScreen(View v, Rect rectangle, boolean immediate) { return false; }
    public static void setLongClickable(View v, boolean longClickable) { flags(v).longClickable = longClickable; }
    public static void setHovered(View v, boolean hovered) { flags(v).hovered = hovered; }
    public static void setDuplicateParentStateEnabled(View v, boolean enabled) { flags(v).duplicateParentState = enabled; }

    // ---- 안드로이드 6.0 뒤에 생긴 것들: 받기만 한다 ----

    public static void setImportantForAutofill(View v, int mode) { }
    public static int getImportantForAutofill(View v) { return 0; }
    public static boolean isImportantForAutofill(View v) { return false; }
    public static void setAutofillHints(View v, String[] autofillHints) { }
    public static String[] getAutofillHints(View v) { return null; }
    public static void setKeyboardNavigationCluster(View v, boolean isCluster) { }
    public static boolean isKeyboardNavigationCluster(View v) { return false; }
    public static void setFocusedByDefault(View v, boolean isFocusedByDefault) { }
    public static boolean isFocusedByDefault(View v) { return false; }
    public static void setDefaultFocusHighlightEnabled(View v, boolean enabled) { }
    public static boolean getDefaultFocusHighlightEnabled(View v) { return false; }
    public static void setTooltipText(View v, CharSequence tooltipText) { }
    public static CharSequence getTooltipText(View v) { return null; }
    public static void setForceDarkAllowed(View v, boolean allow) { }
    public static boolean isForceDarkAllowed(View v) { return false; }
    public static void setScreenReaderFocusable(View v, boolean screenReaderFocusable) { }
    public static void setAccessibilityHeading(View v, boolean isHeading) { }
    public static void setAccessibilityPaneTitle(View v, CharSequence title) { }
    public static void setNextClusterForwardId(View v, int id) { }
    public static void setRevealOnFocusHint(View v, boolean revealOnFocus) { }
    public static void saveAttributeDataForStyleable(View v, android.content.Context context,
            int[] styleable, android.util.AttributeSet attrs, android.content.res.TypedArray t,
            int defStyleAttr, int defStyleRes) { }
    public static void setSystemGestureExclusionRects(View v, java.util.List rects) { }
    public static void setPointerIcon(View v, android.view.PointerIcon pointerIcon) { }
    public static void setContextClickable(View v, boolean contextClickable) { }
    public static boolean isContextClickable(View v) { return false; }
    public static void setImportantForContentCapture(View v, int mode) { }
    public static int getImportantForContentCapture(View v) { return 0; }
    public static void setTransitionVisibility(View v, int visibility) { v.setVisibility(visibility); }
    public static void setTransitionAlpha(View v, float alpha) { v.setAlpha(alpha); }
    public static float getTransitionAlpha(View v) { return v.getAlpha(); }
}
