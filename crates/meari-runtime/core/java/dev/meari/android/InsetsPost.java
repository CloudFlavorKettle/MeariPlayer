/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.android;

import android.view.View;
import android.view.WindowInsets;

/**
 * 창 가장자리를 알려 달라고 한 뷰에 알려 주는 일. 폰에서는 뷰가 창에 붙을 때 알려 주는데,
 * 메아리에서는 달라고 한 바로 다음 차례(와 다시 달라고 할 때)에 "가장자리 없음"을 알린다.
 */
public final class InsetsPost implements Runnable {
    private final View view;
    private final View.OnApplyWindowInsetsListener listener;

    private InsetsPost(View view, View.OnApplyWindowInsetsListener listener) {
        this.view = view;
        this.listener = listener;
    }

    /** 런타임이 부른다 (`View.setOnApplyWindowInsetsListener`, `requestApplyInsets`). */
    public static void send(View view, View.OnApplyWindowInsetsListener listener) {
        if (view != null && listener != null) {
            view.post(new InsetsPost(view, listener));
        }
    }

    public void run() {
        listener.onApplyWindowInsets(view, new WindowInsets());
    }
}
