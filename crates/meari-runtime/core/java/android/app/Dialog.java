/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.content.Context;
import android.content.DialogInterface;
import android.os.Bundle;
import android.view.KeyEvent;
import android.view.View;
import android.view.Window;
import android.widget.LinearLayout;
import android.widget.TextView;
import dev.meari.android.Host;

/**
 * 화면 위에 뜨는 작은 창. 내용은 보통 뷰들로 만들고, 런타임이 화면 가운데에 올려
 * 그 아래를 어둡게 덮는다. 떠 있는 동안에는 대화 상자만 입력을 받는다.
 */
public class Dialog implements DialogInterface, android.view.Window.Callback {
    private final Context context;
    private CharSequence title;
    private View content;
    private LinearLayout panel;
    private Window window;
    private Activity owner;
    private boolean created;
    private boolean showing;
    private boolean cancelable = true;
    private boolean cancelOutside = true;
    private boolean backDown;
    private OnCancelListener onCancel;
    private OnDismissListener onDismiss;
    private OnShowListener onShow;

    public Dialog(Context context) {
        this.context = context;
        if (context instanceof Activity) {
            owner = (Activity) context;
        }
    }

    public Dialog(Context context, int themeResId) {
        this(context);
    }

    protected Dialog(Context context, boolean cancelable, OnCancelListener cancelListener) {
        this(context);
        this.cancelable = cancelable;
        this.onCancel = cancelListener;
    }

    public final Context getContext() {
        return context;
    }

    public final void setOwnerActivity(Activity activity) {
        owner = activity;
    }

    public final Activity getOwnerActivity() {
        return owner;
    }

    /**
     * 창이 자기 틀을 만들 때 부른다 (메아리의 것): 이제부터 그 틀이 대화 상자의 내용이 되고,
     * 지금까지의 내용을 돌려준다 (틀 안으로 옮기라고).
     */
    public View windowContent(View frame) {
        View before = content;
        content = frame;
        windowFrame = (android.view.ViewGroup) frame;
        return before;
    }

    private android.view.ViewGroup windowFrame;

    public Window getWindow() {
        if (window == null) {
            window = new Window();
            window.own(this);
            // 폰에서처럼 대화 상자의 창은 대화 상자를 부른다 (앱의 부품이 감싸려고 꺼내 본다).
            window.setCallback(this);
        }
        return window;
    }

    public final boolean requestWindowFeature(int featureId) {
        return true;
    }

    public void setTitle(CharSequence title) {
        this.title = title;
        refresh();
    }

    public void setTitle(int titleId) {
        setTitle(context.getString(titleId));
    }

    public void setContentView(View view) {
        if (windowFrame != null) {
            // 창의 틀이 이미 내용이다: 그 안의 것만 바꾼다.
            windowFrame.removeAllViews();
            if (view != null) {
                windowFrame.addView(view);
            }
            return;
        }
        detach();
        content = view;
        refresh();
    }

    public void setContentView(int layoutResID) {
        setContentView(Host.inflate(context, layoutResID));
    }

    public View findViewById(int id) {
        return content == null ? null : content.findViewById(id);
    }

    public boolean isShowing() {
        return showing;
    }

    public void show() {
        if (showing) {
            return;
        }
        if (!created) {
            created = true;
            onCreate(null);
        }
        onStart();
        panel = new LinearLayout(context);
        panel.setOrientation(LinearLayout.VERTICAL);
        panel.setPadding(20, 16, 20, 12);
        panel.setBackgroundColor(Host.panelColor());
        fill(panel);
        showing = true;
        Host.showDialog(this, panel);
        if (onShow != null) {
            onShow.onShow(this);
        }
    }

    /** 이미 떠 있는 대화 상자의 내용을 다시 만든다. */
    void refresh() {
        if (showing) {
            detach();
            fill(panel);
        }
    }

    /** 대화 상자의 판에 내용을 넣는다: 제목, 그리고 앱이 정한 내용. */
    void fill(LinearLayout panel) {
        if (title != null && title.length() > 0) {
            TextView text = new TextView(context);
            text.setText(title);
            text.setTextSize(20);
            text.setPadding(4, 4, 4, 12);
            panel.addView(text);
        }
        if (content != null) {
            panel.addView(content);
        }
    }

    /** 판에 넣었던 뷰들을 떼어, 다음에 다시 넣을 수 있게 한다. */
    void detach() {
        if (panel != null) {
            panel.removeAllViews();
        }
    }

    public void hide() {
        if (showing) {
            Host.hideDialog(this);
        }
    }

    @Override
    public void dismiss() {
        if (!showing) {
            return;
        }
        showing = false;
        Host.hideDialog(this);
        detach();
        panel = null;
        onStop();
        if (onDismiss != null) {
            onDismiss.onDismiss(this);
        }
    }

    @Override
    public void cancel() {
        if (showing && onCancel != null) {
            onCancel.onCancel(this);
        }
        dismiss();
    }

    public void setCancelable(boolean flag) {
        cancelable = flag;
    }

    public void setCanceledOnTouchOutside(boolean cancel) {
        if (cancel) {
            cancelable = true;
        }
        cancelOutside = cancel;
    }

    public void setOnCancelListener(OnCancelListener listener) {
        onCancel = listener;
    }

    public void setOnDismissListener(OnDismissListener listener) {
        onDismiss = listener;
    }

    public void setOnShowListener(OnShowListener listener) {
        onShow = listener;
    }

    protected void onCreate(Bundle savedInstanceState) {
    }

    protected void onStart() {
    }

    protected void onStop() {
    }

    /** 뒤로 가기: 닫을 수 있는 대화 상자면 취소한다. */
    public void onBackPressed() {
        if (cancelable) {
            cancel();
        }
    }

    public boolean onKeyDown(int keyCode, KeyEvent event) {
        backDown = keyCode == KeyEvent.KEYCODE_BACK;
        return backDown;
    }

    public boolean onKeyUp(int keyCode, KeyEvent event) {
        boolean tracked = backDown;
        backDown = false;
        if (keyCode == KeyEvent.KEYCODE_BACK && tracked) {
            onBackPressed();
            return true;
        }
        return false;
    }

    /** 런타임이 부른다: 대화 상자 바깥을 눌렀다 뗐다. */
    public void touchedOutside() {
        if (cancelable && cancelOutside) {
            cancel();
        }
    }

    // ---- 창에 일어난 일을 받는 것 (Window.Callback). 메아리는 대화 상자의 뷰에 바로 전하므로
    // 이 메서드들은 앱의 부품이 부를 때만 돈다. ----

    public boolean dispatchKeyEvent(android.view.KeyEvent event) {
        return event.getAction() == android.view.KeyEvent.ACTION_DOWN
                ? onKeyDown(event.getKeyCode(), event) : onKeyUp(event.getKeyCode(), event);
    }

    public boolean dispatchPopulateAccessibilityEvent(
            android.view.accessibility.AccessibilityEvent event) {
        return false;
    }

    public boolean dispatchKeyShortcutEvent(android.view.KeyEvent event) {
        return false;
    }

    public boolean dispatchTouchEvent(android.view.MotionEvent event) {
        return false;
    }

    public boolean dispatchTrackballEvent(android.view.MotionEvent event) {
        return false;
    }

    public boolean dispatchGenericMotionEvent(android.view.MotionEvent event) {
        return false;
    }

    public android.view.View onCreatePanelView(int featureId) {
        return null;
    }

    public boolean onCreatePanelMenu(int featureId, android.view.Menu menu) {
        return false;
    }

    public boolean onPreparePanel(int featureId, android.view.View view, android.view.Menu menu) {
        return true;
    }

    public boolean onMenuOpened(int featureId, android.view.Menu menu) {
        return true;
    }

    public boolean onMenuItemSelected(int featureId, android.view.MenuItem item) {
        return false;
    }

    public void onWindowAttributesChanged(android.view.WindowManager.LayoutParams attrs) {
    }

    public void onContentChanged() {
    }

    public void onWindowFocusChanged(boolean hasFocus) {
    }

    public void onAttachedToWindow() {
    }

    public void onDetachedFromWindow() {
    }

    public void onPanelClosed(int featureId, android.view.Menu menu) {
    }

    public boolean onSearchRequested() {
        return false;
    }

    public android.view.ActionMode onWindowStartingActionMode(
            android.view.ActionMode.Callback callback) {
        return null;
    }

    public void onActionModeStarted(android.view.ActionMode mode) {
    }

    public void onActionModeFinished(android.view.ActionMode mode) {
    }
}
