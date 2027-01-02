/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.app.Dialog;
import android.content.Context;
import android.content.DialogInterface;
import android.graphics.drawable.Drawable;
import android.util.AttributeSet;
import android.view.View;

/**
 * 뷰 곁에 띄우는 작은 창 (펼쳐지는 목록, 띠의 메뉴 등). 메아리에서는 대화 상자로 뜬다: 내용은
 * 같지만 자리는 붙일 뷰의 곁이 아니라 화면 가운데이고, 바깥을 누르면 닫힌다.
 */
public class PopupWindow {
    public static final int INPUT_METHOD_FROM_FOCUSABLE = 0;
    public static final int INPUT_METHOD_NEEDED = 1;
    public static final int INPUT_METHOD_NOT_NEEDED = 2;

    public interface OnDismissListener {
        void onDismiss();
    }

    private Context context;
    private View content;
    private Dialog dialog;
    private int width;
    private int height;
    private boolean focusable;
    private boolean outsideTouchable;
    private boolean touchable = true;
    private boolean clipping = true;
    private Drawable background;
    private OnDismissListener dismissListener;
    private float elevation;
    private int animationStyle = -1;
    private int inputMethodMode;
    private int softInputMode;

    public PopupWindow() {
        this((View) null, 0, 0);
    }

    public PopupWindow(Context context) {
        this(context, null);
    }

    public PopupWindow(Context context, AttributeSet attrs) {
        this.context = context;
    }

    public PopupWindow(Context context, AttributeSet attrs, int defStyleAttr) {
        this.context = context;
    }

    public PopupWindow(Context context, AttributeSet attrs, int defStyleAttr, int defStyleRes) {
        this.context = context;
    }

    public PopupWindow(View contentView) {
        this(contentView, 0, 0);
    }

    public PopupWindow(int width, int height) {
        this(null, width, height);
    }

    public PopupWindow(View contentView, int width, int height) {
        this(contentView, width, height, false);
    }

    public PopupWindow(View contentView, int width, int height, boolean focusable) {
        if (contentView != null) {
            context = contentView.getContext();
        }
        content = contentView;
        this.width = width;
        this.height = height;
        this.focusable = focusable;
    }

    public View getContentView() {
        return content;
    }

    public void setContentView(View contentView) {
        if (isShowing()) {
            return;
        }
        content = contentView;
        if (context == null && contentView != null) {
            context = contentView.getContext();
        }
    }

    public Drawable getBackground() {
        return background;
    }

    public void setBackgroundDrawable(Drawable background) {
        this.background = background;
    }

    public float getElevation() {
        return elevation;
    }

    public void setElevation(float elevation) {
        this.elevation = elevation;
    }

    public int getAnimationStyle() {
        return animationStyle;
    }

    public void setAnimationStyle(int animationStyle) {
        this.animationStyle = animationStyle;
    }

    public boolean isFocusable() {
        return focusable;
    }

    public void setFocusable(boolean focusable) {
        this.focusable = focusable;
    }

    public int getInputMethodMode() {
        return inputMethodMode;
    }

    public void setInputMethodMode(int mode) {
        inputMethodMode = mode;
    }

    public int getSoftInputMode() {
        return softInputMode;
    }

    public void setSoftInputMode(int mode) {
        softInputMode = mode;
    }

    public boolean isTouchable() {
        return touchable;
    }

    public void setTouchable(boolean touchable) {
        this.touchable = touchable;
    }

    public boolean isOutsideTouchable() {
        return outsideTouchable;
    }

    public void setOutsideTouchable(boolean touchable) {
        outsideTouchable = touchable;
    }

    public boolean isClippingEnabled() {
        return clipping;
    }

    public void setClippingEnabled(boolean enabled) {
        clipping = enabled;
    }

    public void setSplitTouchEnabled(boolean enabled) {
    }

    public void setOverlapAnchor(boolean overlapAnchor) {
    }

    public boolean getOverlapAnchor() {
        return false;
    }

    public void setWindowLayoutType(int layoutType) {
    }

    public int getWindowLayoutType() {
        return 1000;
    }

    public void setWindowLayoutMode(int widthSpec, int heightSpec) {
    }

    public void setAttachedInDecor(boolean enabled) {
    }

    public void setIgnoreCheekPress() {
    }

    public void setTouchInterceptor(View.OnTouchListener l) {
    }

    public int getHeight() {
        return height;
    }

    public void setHeight(int height) {
        this.height = height;
    }

    public int getWidth() {
        return width;
    }

    public void setWidth(int width) {
        this.width = width;
    }

    public boolean isShowing() {
        return dialog != null && dialog.isShowing();
    }

    public boolean isAboveAnchor() {
        return false;
    }

    public int getMaxAvailableHeight(View anchor) {
        return getMaxAvailableHeight(anchor, 0);
    }

    public int getMaxAvailableHeight(View anchor, int yOffset) {
        return anchor.getResources().getDisplayMetrics().heightPixels;
    }

    public int getMaxAvailableHeight(View anchor, int yOffset, boolean ignoreBottomDecorations) {
        return getMaxAvailableHeight(anchor, yOffset);
    }

    public void showAtLocation(View parent, int gravity, int x, int y) {
        open();
    }

    public void showAsDropDown(View anchor) {
        open();
    }

    public void showAsDropDown(View anchor, int xoff, int yoff) {
        open();
    }

    public void showAsDropDown(View anchor, int xoff, int yoff, int gravity) {
        open();
    }

    private void open() {
        if (isShowing() || content == null) {
            return;
        }
        if (content.getParent() instanceof android.view.ViewGroup) {
            ((android.view.ViewGroup) content.getParent()).removeView(content);
        }
        dialog = new Dialog(context != null ? context : content.getContext());
        dialog.setContentView(content);
        dialog.setCanceledOnTouchOutside(true);
        dialog.setOnDismissListener(new DialogInterface.OnDismissListener() {
            @Override
            public void onDismiss(DialogInterface closed) {
                dialog = null;
                if (dismissListener != null) {
                    dismissListener.onDismiss();
                }
            }
        });
        dialog.show();
    }

    public void dismiss() {
        if (dialog != null) {
            dialog.dismiss();
        }
    }

    public void setOnDismissListener(OnDismissListener onDismissListener) {
        dismissListener = onDismissListener;
    }

    public void update() {
    }

    public void update(int width, int height) {
        this.width = width;
        this.height = height;
    }

    public void update(int x, int y, int width, int height) {
        update(width, height);
    }

    public void update(int x, int y, int width, int height, boolean force) {
        update(width, height);
    }

    public void update(View anchor, int width, int height) {
        update(width, height);
    }

    public void update(View anchor, int xoff, int yoff, int width, int height) {
        update(width, height);
    }
}
