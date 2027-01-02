/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.graphics.Insets;

/**
 * 창의 가장자리에서 시스템(상태 띠, 화면 키보드 등)이 차지하는 자리. 메아리의 앱 창에는 그런
 * 것이 없어 모두 0이다.
 */
public final class WindowInsets {
    public static final WindowInsets CONSUMED = new WindowInsets();

    public WindowInsets() {
    }

    /** 가장자리를 그만큼 줄인 것: 이미 모두 0이다. */
    public WindowInsets inset(int left, int top, int right, int bottom) {
        return this;
    }

    public WindowInsets inset(android.graphics.Insets insets) {
        return this;
    }

    /** 베끼기: 모두 0이라 베낄 것이 없다. */
    public WindowInsets(WindowInsets src) {
    }

    /** 가장자리를 차지하는 것들의 종류 (비트로 모은다). */
    /** 가장자리 값을 만들어 내는 것. 메아리의 가장자리는 언제나 0이라 무엇을 넣어도 0이 나온다. */
    public static final class Builder {
        public Builder() {
        }

        public Builder(WindowInsets insets) {
        }

        public Builder setSystemWindowInsets(android.graphics.Insets insets) { return this; }
        public Builder setSystemGestureInsets(android.graphics.Insets insets) { return this; }
        public Builder setMandatorySystemGestureInsets(android.graphics.Insets insets) { return this; }
        public Builder setTappableElementInsets(android.graphics.Insets insets) { return this; }
        public Builder setStableInsets(android.graphics.Insets insets) { return this; }
        public Builder setInsets(int typeMask, android.graphics.Insets insets) { return this; }
        public Builder setInsetsIgnoringVisibility(int typeMask, android.graphics.Insets insets) { return this; }
        public Builder setVisible(int typeMask, boolean visible) { return this; }
        public Builder setDisplayCutout(android.view.DisplayCutout displayCutout) { return this; }

        public WindowInsets build() {
            return new WindowInsets();
        }
    }

    public static final class Type {
        private Type() {
        }

        public static int statusBars() {
            return 1;
        }

        public static int navigationBars() {
            return 2;
        }

        public static int captionBar() {
            return 4;
        }

        public static int ime() {
            return 8;
        }

        public static int systemGestures() {
            return 16;
        }

        public static int mandatorySystemGestures() {
            return 32;
        }

        public static int tappableElement() {
            return 64;
        }

        public static int displayCutout() {
            return 128;
        }

        public static int systemBars() {
            return 1 | 2 | 4;
        }
    }

    public int getSystemWindowInsetLeft() {
        return 0;
    }

    public int getSystemWindowInsetTop() {
        return 0;
    }

    public int getSystemWindowInsetRight() {
        return 0;
    }

    public int getSystemWindowInsetBottom() {
        return 0;
    }

    public int getStableInsetLeft() {
        return 0;
    }

    public int getStableInsetTop() {
        return 0;
    }

    public int getStableInsetRight() {
        return 0;
    }

    public int getStableInsetBottom() {
        return 0;
    }

    public boolean hasSystemWindowInsets() {
        return false;
    }

    public boolean hasInsets() {
        return false;
    }

    public Insets getSystemWindowInsets() {
        return Insets.NONE;
    }

    public Insets getInsets(int typeMask) {
        return Insets.NONE;
    }

    public Insets getInsetsIgnoringVisibility(int typeMask) {
        return Insets.NONE;
    }

    /** 그 종류가 지금 보이는가. 화면 키보드와 시스템의 띠는 메아리에 없다. */
    public boolean isVisible(int typeMask) {
        return false;
    }

    /** 파먹은 자리가 없으면 폰에서도 null이다. */
    public DisplayCutout getDisplayCutout() {
        return null;
    }

    public boolean isRound() {
        return false;
    }

    public boolean isConsumed() {
        return true;
    }

    public WindowInsets consumeSystemWindowInsets() {
        return this;
    }

    public WindowInsets consumeStableInsets() {
        return this;
    }

    public WindowInsets consumeDisplayCutout() {
        return this;
    }

    public WindowInsets replaceSystemWindowInsets(int left, int top, int right, int bottom) {
        return this;
    }
}
