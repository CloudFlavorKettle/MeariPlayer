/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.view.Menu;
import android.view.MenuInflater;
import android.view.MenuItem;
import android.view.View;
import dev.meari.android.MenuImpl;

/**
 * 뷰 곁에 뜨는 작은 메뉴. 메아리에서는 옵션 메뉴처럼 화면 가운데의 대화 상자로 뜬다 (뷰 곁에
 * 붙지 않는다).
 */
public class PopupMenu {
    public interface OnMenuItemClickListener {
        boolean onMenuItemClick(MenuItem item);
    }

    public interface OnDismissListener {
        void onDismiss(PopupMenu menu);
    }

    private final Context context;
    private final MenuImpl menu;
    private OnMenuItemClickListener itemListener;
    private OnDismissListener dismissListener;
    private int gravity;

    public PopupMenu(Context context, View anchor) {
        this(context, anchor, 0);
    }

    public PopupMenu(Context context, View anchor, int gravity) {
        this.context = context;
        this.menu = new MenuImpl(context);
        this.gravity = gravity;
    }

    public PopupMenu(Context context, View anchor, int gravity, int popupStyleAttr,
            int popupStyleRes) {
        this(context, anchor, gravity);
    }

    public Menu getMenu() {
        return menu;
    }

    public MenuInflater getMenuInflater() {
        return new MenuInflater(context);
    }

    public void inflate(int menuRes) {
        getMenuInflater().inflate(menuRes, menu);
    }

    public void setGravity(int gravity) {
        this.gravity = gravity;
    }

    public int getGravity() {
        return gravity;
    }

    public void setOnMenuItemClickListener(OnMenuItemClickListener listener) {
        itemListener = listener;
    }

    public void setOnDismissListener(OnDismissListener listener) {
        dismissListener = listener;
    }

    public void setForceShowIcon(boolean forceShowIcon) {
    }

    public void show() {
        menu.showPopup(context, new MenuImpl.Picker() {
            public boolean picked(MenuItem item) {
                return itemListener != null && itemListener.onMenuItemClick(item);
            }
        }, new Runnable() {
            public void run() {
                if (dismissListener != null) {
                    dismissListener.onDismiss(PopupMenu.this);
                }
            }
        });
    }

    /** 떠 있는 메뉴를 닫는다: 메아리의 메뉴는 고르거나 바깥을 눌러야 닫힌다. */
    public void dismiss() {
    }
}
