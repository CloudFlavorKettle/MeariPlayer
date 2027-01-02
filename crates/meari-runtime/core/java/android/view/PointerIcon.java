/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.content.Context;

/** 마우스 화살표의 모양. 메아리는 윈도우의 화살표를 그대로 쓴다: 값만 담는다. */
public final class PointerIcon {
    public static final int TYPE_NULL = 0;
    public static final int TYPE_ARROW = 1000;
    public static final int TYPE_HAND = 1002;
    public static final int TYPE_TEXT = 1008;
    public static final int TYPE_DEFAULT = TYPE_ARROW;

    private final int type;

    private PointerIcon(int type) {
        this.type = type;
    }

    public static PointerIcon getSystemIcon(Context context, int type) {
        return new PointerIcon(type);
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof PointerIcon && ((PointerIcon) other).type == type;
    }

    @Override
    public int hashCode() {
        return type;
    }
}
