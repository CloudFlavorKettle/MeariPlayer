/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.view.View;
import android.view.ViewGroup;

/** 확대·축소 단추를 띄우는 것. 메아리에는 그 단추가 없어 보이지 않는다. */
public class ZoomButtonsController {
    public interface OnZoomListener {
        void onVisibilityChanged(boolean visible);

        void onZoom(boolean zoomIn);
    }

    private final View owner;
    private OnZoomListener listener;
    private boolean visible;

    public ZoomButtonsController(View ownerView) {
        owner = ownerView;
    }

    public void setZoomInEnabled(boolean enabled) {
    }

    public void setZoomOutEnabled(boolean enabled) {
    }

    public void setZoomSpeed(long speed) {
    }

    public void setOnZoomListener(OnZoomListener listener) {
        this.listener = listener;
    }

    public void setFocusable(boolean focusable) {
    }

    public boolean isAutoDismissed() {
        return true;
    }

    public void setAutoDismissed(boolean autoDismiss) {
    }

    public boolean isVisible() {
        return false;
    }

    public void setVisible(boolean visible) {
    }

    public ViewGroup getContainer() {
        return new FrameLayout(owner.getContext());
    }

    public View getZoomControls() {
        return new View(owner.getContext());
    }
}
