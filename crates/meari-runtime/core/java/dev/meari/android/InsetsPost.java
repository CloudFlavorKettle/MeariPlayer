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
        // 알림을 받는 도중에 같은 뷰가 다시 달라고 하면 보내지 않는다: 답이 같고(언제나 0),
        // 폰에서는 다음 화면 그리기까지 미뤄질 일이 메아리에서는 끝없이 되풀이된다.
        if (view != null && listener != null && !RUNNING.contains(view)) {
            view.post(new InsetsPost(view, listener));
        }
    }

    /** 지금 알림을 받고 있는 뷰들. */
    private static final java.util.ArrayList<View> RUNNING = new java.util.ArrayList<View>();

    public void run() {
        RUNNING.add(view);
        try {
            listener.onApplyWindowInsets(view, new WindowInsets());
        } finally {
            RUNNING.remove(view);
        }
    }
}
