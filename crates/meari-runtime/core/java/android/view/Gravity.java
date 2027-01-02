/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.graphics.Rect;

/** 놓을 자리를 나타내는 숫자들과, 그 숫자로 네모를 놓는 셈. */
public class Gravity {
    public static final int NO_GRAVITY = 0x0000;
    public static final int AXIS_SPECIFIED = 0x0001;
    public static final int AXIS_PULL_BEFORE = 0x0002;
    public static final int AXIS_PULL_AFTER = 0x0004;
    public static final int AXIS_CLIP = 0x0008;
    public static final int AXIS_X_SHIFT = 0;
    public static final int AXIS_Y_SHIFT = 4;
    public static final int TOP = 0x30;
    public static final int BOTTOM = 0x50;
    public static final int LEFT = 0x03;
    public static final int RIGHT = 0x05;
    public static final int CENTER_VERTICAL = 0x10;
    public static final int FILL_VERTICAL = 0x70;
    public static final int CENTER_HORIZONTAL = 0x01;
    public static final int FILL_HORIZONTAL = 0x07;
    public static final int CENTER = 0x11;
    public static final int FILL = 0x77;
    public static final int CLIP_VERTICAL = 0x80;
    public static final int CLIP_HORIZONTAL = 0x08;
    public static final int RELATIVE_LAYOUT_DIRECTION = 0x00800000;
    public static final int HORIZONTAL_GRAVITY_MASK = 0x07;
    public static final int VERTICAL_GRAVITY_MASK = 0x70;
    public static final int DISPLAY_CLIP_VERTICAL = 0x10000000;
    public static final int DISPLAY_CLIP_HORIZONTAL = 0x01000000;
    public static final int START = RELATIVE_LAYOUT_DIRECTION | LEFT;
    public static final int END = RELATIVE_LAYOUT_DIRECTION | RIGHT;
    public static final int RELATIVE_HORIZONTAL_GRAVITY_MASK = START | END;

    public static void apply(int gravity, int w, int h, Rect container, Rect outRect) {
        apply(gravity, w, h, container, 0, 0, outRect);
    }

    public static void apply(int gravity, int w, int h, Rect container, Rect outRect,
            int layoutDirection) {
        apply(gravity, w, h, container, 0, 0, outRect);
    }

    public static void apply(int gravity, int w, int h, Rect container, int xAdj, int yAdj,
            Rect outRect, int layoutDirection) {
        apply(gravity, w, h, container, xAdj, yAdj, outRect);
    }

    /** 크기 (w, h)인 네모를 container 안의 gravity 자리에 놓아 outRect에 적는다. */
    public static void apply(int gravity, int w, int h, Rect container, int xAdj, int yAdj,
            Rect outRect) {
        switch (gravity & HORIZONTAL_GRAVITY_MASK) {
            case LEFT:
                outRect.left = container.left + xAdj;
                outRect.right = outRect.left + w;
                break;
            case RIGHT:
                outRect.right = container.right - xAdj;
                outRect.left = outRect.right - w;
                break;
            case FILL_HORIZONTAL:
                outRect.left = container.left + xAdj;
                outRect.right = container.right + xAdj;
                break;
            default:
                outRect.left = container.left + (container.right - container.left - w) / 2 + xAdj;
                outRect.right = outRect.left + w;
                break;
        }
        switch (gravity & VERTICAL_GRAVITY_MASK) {
            case TOP:
                outRect.top = container.top + yAdj;
                outRect.bottom = outRect.top + h;
                break;
            case BOTTOM:
                outRect.bottom = container.bottom - yAdj;
                outRect.top = outRect.bottom - h;
                break;
            case FILL_VERTICAL:
                outRect.top = container.top + yAdj;
                outRect.bottom = container.bottom + yAdj;
                break;
            default:
                outRect.top = container.top + (container.bottom - container.top - h) / 2 + yAdj;
                outRect.bottom = outRect.top + h;
                break;
        }
    }

    public static boolean isVertical(int gravity) {
        return gravity > 0 && (gravity & VERTICAL_GRAVITY_MASK) != 0;
    }

    public static boolean isHorizontal(int gravity) {
        return gravity > 0 && (gravity & (HORIZONTAL_GRAVITY_MASK
                | RELATIVE_HORIZONTAL_GRAVITY_MASK)) != 0;
    }

    /** 시작·끝을 왼쪽·오른쪽으로 (글은 언제나 왼쪽에서 오른쪽이다). */
    public static int getAbsoluteGravity(int gravity, int layoutDirection) {
        return gravity & ~RELATIVE_LAYOUT_DIRECTION;
    }
}
