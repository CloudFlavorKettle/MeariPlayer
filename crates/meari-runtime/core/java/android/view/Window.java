/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import dev.meari.android.Host;

/**
 * Activity의 창. 메아리에서 창의 꾸밈(제목 줄, 전체 화면, 화면 켜 두기)은 윈도우의 것이라
 * 앱이 바꿀 수 없다. 요청은 받아서 적어 두기만 한다.
 */
public class Window {
    public static final int FEATURE_NO_TITLE = 1;

    /**
     * 창에 일어난 일(키, 터치, 메뉴 등)을 받는 것. 폰에서는 화면(Activity)이 이것이고, 앱의
     * 부품(AppCompat 등)이 자기 것으로 감싸 끼워 넣는다. 메아리는 일을 화면에 바로 전하므로
     * 끼워 넣은 것은 기억만 하고 부르지 않는다.
     */
    public interface Callback {
        boolean dispatchKeyEvent(KeyEvent event);

        boolean dispatchKeyShortcutEvent(KeyEvent event);

        boolean dispatchTouchEvent(MotionEvent event);

        boolean dispatchTrackballEvent(MotionEvent event);

        boolean dispatchGenericMotionEvent(MotionEvent event);

        boolean dispatchPopulateAccessibilityEvent(
                android.view.accessibility.AccessibilityEvent event);

        View onCreatePanelView(int featureId);

        boolean onCreatePanelMenu(int featureId, Menu menu);

        boolean onPreparePanel(int featureId, View view, Menu menu);

        boolean onMenuOpened(int featureId, Menu menu);

        boolean onMenuItemSelected(int featureId, MenuItem item);

        void onWindowAttributesChanged(WindowManager.LayoutParams attrs);

        void onContentChanged();

        void onWindowFocusChanged(boolean hasFocus);

        void onAttachedToWindow();

        void onDetachedFromWindow();

        void onPanelClosed(int featureId, Menu menu);

        boolean onSearchRequested();

        ActionMode onWindowStartingActionMode(ActionMode.Callback callback);

        void onActionModeStarted(ActionMode mode);

        void onActionModeFinished(ActionMode mode);
    }

    public static final int FEATURE_OPTIONS_PANEL = 0;
    public static final int FEATURE_ACTION_BAR = 8;
    public static final int FEATURE_ACTION_BAR_OVERLAY = 9;
    public static final int FEATURE_ACTION_MODE_OVERLAY = 10;
    public static final int FEATURE_CONTEXT_MENU = 6;
    public static final int ID_ANDROID_CONTENT = 0x01020002;

    private int flags;
    private Callback callback;
    /** 이 창을 가진 화면(Activity). 런타임이 읽는다 (이름을 바꾸지 말 것). */
    private Object owner;

    /** 런타임이 창을 만들 때 부른다. */
    public void own(Object owner) {
        this.owner = owner;
    }

    public void setCallback(Callback callback) {
        this.callback = callback;
    }

    public final Callback getCallback() {
        return callback;
    }

    public boolean hasFeature(int feature) {
        return false;
    }

    // ---- 대화 상자의 창: 화면의 창과 따로인 자기 틀을 갖는다 ----

    /** 대화 상자의 창일 때, 그 내용을 담는 틀 (처음 찾을 때 만든다). */
    private ViewGroup dialogFrame;

    private boolean ofDialog() {
        return owner instanceof android.app.Dialog;
    }

    private ViewGroup dialogFrame() {
        if (dialogFrame == null) {
            android.app.Dialog dialog = (android.app.Dialog) owner;
            dialogFrame = new android.widget.FrameLayout(dialog.getContext());
            dialogFrame.setId(ID_ANDROID_CONTENT);
            // 대화 상자에 이미 내용이 있으면 틀 안으로 옮긴다.
            View already = dialog.windowContent(dialogFrame);
            if (already != null) {
                dialogFrame.addView(already);
            }
        }
        return dialogFrame;
    }

    public android.content.Context getContext() {
        if (ofDialog()) {
            return ((android.app.Dialog) owner).getContext();
        }
        if (owner instanceof android.content.Context) {
            return (android.content.Context) owner;
        }
        return callback instanceof android.content.Context
                ? (android.content.Context) callback : null;
    }

    public View findViewById(int id) {
        if (ofDialog()) {
            return dialogFrame().findViewById(id);
        }
        View decor = getDecorView();
        View found = decor == null ? null : decor.findViewById(id);
        // 화면을 담는 틀은 폰에서처럼 언제나 있다 (없으면 이때 만든다).
        if (found == null && id == ID_ANDROID_CONTENT) {
            return Host.contentFrame(this);
        }
        return found;
    }

    /**
     * 창의 내용을 이 뷰로 바꾼다. 화면(Activity)의 setContentView를 거치지 않는다: 앱이 가져온
     * 부품(AppCompat)이 화면의 setContentView를 가로챈 뒤 자기 틀을 이리로 넣기 때문이다.
     */
    public void setContentView(View view) {
        if (ofDialog()) {
            ViewGroup frame = dialogFrame();
            frame.removeAllViews();
            if (view != null) {
                frame.addView(view);
            }
            return;
        }
        Host.setWindowContent(this, view);
    }

    public void setContentView(View view, ViewGroup.LayoutParams params) {
        setContentView(view);
    }

    public void setContentView(int layoutResID) {
        setContentView(getLayoutInflater().inflate(layoutResID, null));
    }

    public LayoutInflater getLayoutInflater() {
        android.content.Context context = getContext();
        return context == null ? null : LayoutInflater.from(context);
    }

    public Window() {
    }

    public void addFlags(int flags) {
        setFlags(flags, flags);
    }

    public void clearFlags(int flags) {
        setFlags(0, flags);
    }

    public void setFlags(int flags, int mask) {
        Host.notice("Window.setFlags (창의 꾸밈은 윈도우의 것이라 바뀌지 않음)");
        this.flags = (this.flags & ~mask) | (flags & mask);
    }

    /** 창의 맨 바깥 뷰. 메아리에서는 화면의 내용 뷰(없으면 빈 뷰)다. */
    /** 창의 제목: 메아리의 앱 창 제목은 앱 이름 그대로 둔다 (받기만 한다). */
    public void setTitle(CharSequence title) {
    }

    public void setTitleColor(int textColor) {
    }

    public WindowManager getWindowManager() {
        return (WindowManager) dev.meari.android.Host.anyContext().getSystemService("window");
    }

    public View getDecorView() {
        if (ofDialog()) {
            return dialogFrame();
        }
        View decor = Host.decorView(this);
        // 아직 화면을 정하지 않았으면 화면을 담는 틀이 맨 바깥 뷰다.
        return decor != null ? decor : Host.contentFrame(this);
    }

    public View peekDecorView() {
        if (ofDialog()) {
            return dialogFrame;
        }
        return Host.decorView(this);
    }

    public int getNavigationBarColor() {
        return 0xFF000000;
    }

    public int getStatusBarColor() {
        return 0xFF000000;
    }

    public void setNavigationBarColor(int color) {
        Host.notice("Window.setNavigationBarColor");
    }

    public void setStatusBarColor(int color) {
        Host.notice("Window.setStatusBarColor");
    }

    public boolean requestFeature(int featureId) {
        return true;
    }

    private WindowManager.LayoutParams attributes = new WindowManager.LayoutParams();

    /** 창에 바라는 것들. 값은 기억만 한다. */
    public WindowManager.LayoutParams getAttributes() {
        return attributes;
    }

    public void setAttributes(WindowManager.LayoutParams attributes) {
        Host.notice("Window.setAttributes (창의 꾸밈은 윈도우의 것이라 바뀌지 않음)");
        if (attributes != null) {
            this.attributes = attributes;
        }
    }

    public void setBackgroundDrawable(android.graphics.drawable.Drawable drawable) {
        Host.notice("Window.setBackgroundDrawable");
    }

    public void setBackgroundDrawableResource(int resId) {
        Host.notice("Window.setBackgroundDrawableResource");
    }

    /** 메아리의 앱 창에는 시스템의 띠가 없어서 어느 쪽이든 같다. */
    public void setDecorFitsSystemWindows(boolean decorFitsSystemWindows) {
    }

    public void setSoftInputMode(int mode) {
        attributes.softInputMode = mode;
    }

    public void setLayout(int width, int height) {
        Host.notice("Window.setLayout");
    }

    public void setGravity(int gravity) {
        attributes.gravity = gravity;
    }
}
