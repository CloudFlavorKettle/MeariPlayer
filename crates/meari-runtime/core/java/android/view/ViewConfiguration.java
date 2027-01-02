/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.content.Context;

/** 터치를 어떻게 읽을지의 기준 값들 (얼마나 움직여야 끌기인지 등). 화면 밀도를 보지 않는 고정 값이다. */
public class ViewConfiguration {
    private static final ViewConfiguration INSTANCE = new ViewConfiguration();

    public boolean shouldShowMenuShortcutsWhenKeyboardPresent() {
        return false;
    }

    public static ViewConfiguration get(Context context) {
        return INSTANCE;
    }

    /** 이만큼(픽셀) 넘게 움직여야 끌기다. 메아리의 밀어 보기와 같은 값. */
    public int getScaledTouchSlop() {
        return 8;
    }

    public static int getTouchSlop() {
        return 8;
    }

    public int getScaledPagingTouchSlop() {
        return 16;
    }

    public int getScaledDoubleTapSlop() {
        return 100;
    }

    public int getScaledEdgeSlop() {
        return 12;
    }

    public int getScaledWindowTouchSlop() {
        return 16;
    }

    public int getScaledMinimumFlingVelocity() {
        return 50;
    }

    public static int getMinimumFlingVelocity() {
        return 50;
    }

    public int getScaledMaximumFlingVelocity() {
        return 8000;
    }

    public static int getMaximumFlingVelocity() {
        return 8000;
    }

    public int getScaledScrollBarSize() {
        return 4;
    }

    public static int getScrollBarSize() {
        return 4;
    }

    public int getScaledFadingEdgeLength() {
        return 12;
    }

    public int getScaledOverscrollDistance() {
        return 0;
    }

    public int getScaledOverflingDistance() {
        return 6;
    }

    public float getScaledHorizontalScrollFactor() {
        return 64f;
    }

    public float getScaledVerticalScrollFactor() {
        return 64f;
    }

    public int getScaledMaximumDrawingCacheSize() {
        return 480 * 800 * 4;
    }

    /** 길게 누르기로 치는 시간 (밀리초). 메아리의 길게 누르기와 같은 값. */
    public static int getLongPressTimeout() {
        return 500;
    }

    public static int getTapTimeout() {
        return 100;
    }

    public static int getDoubleTapTimeout() {
        return 300;
    }

    public static int getJumpTapTimeout() {
        return 500;
    }

    public static int getPressedStateDuration() {
        return 64;
    }

    public static int getKeyRepeatTimeout() {
        return 500;
    }

    public static int getKeyRepeatDelay() {
        return 50;
    }

    public static int getScrollBarFadeDuration() {
        return 250;
    }

    public static int getScrollDefaultDelay() {
        return 300;
    }

    public static float getScrollFriction() {
        return 0.015f;
    }

    public static long getZoomControlsTimeout() {
        return 3000;
    }

    /** 메뉴 키: 윈도우의 메뉴 키가 그 노릇을 한다. */
    public boolean hasPermanentMenuKey() {
        return true;
    }
}
