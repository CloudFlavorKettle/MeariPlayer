/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.android;

import android.view.Display;
import android.view.WindowManager;

public final class WindowManagerImpl implements WindowManager {
    private final Display display = new Display(Host.class);

    @Override
    public Display getDefaultDisplay() {
        return display;
    }
}
