/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 *
 * 바깥 클래스는 런타임이 Rust로 구현한다. 이 파일에서는 안쪽 클래스들만 core.dex에
 * 들어가고, 바깥 클래스는 컴파일을 위한 빈 껍데기다.
 */
package android.view;

public class View {
    public interface OnLongClickListener {
        boolean onLongClick(View v);
    }

    /** 도움 기능(화면 읽어 주기 등)에 뷰를 설명하는 일을 대신 맡는 것. 메아리는 부르지 않는다. */
    public static class AccessibilityDelegate {
        public AccessibilityDelegate() {
        }

        public void onInitializeAccessibilityNodeInfo(View host,
                android.view.accessibility.AccessibilityNodeInfo info) {
        }

        public void sendAccessibilityEvent(View host, int eventType) {
        }

        public boolean performAccessibilityAction(View host, int action,
                android.os.Bundle args) {
            return false;
        }
    }

    public interface OnApplyWindowInsetsListener {
        WindowInsets onApplyWindowInsets(View v, WindowInsets insets);
    }

    public interface OnKeyListener {
        boolean onKey(View v, int keyCode, KeyEvent event);
    }

    public interface OnFocusChangeListener {
        void onFocusChange(View v, boolean hasFocus);
    }

    public interface OnCreateContextMenuListener {
        void onCreateContextMenu(ContextMenu menu, View v, ContextMenu.ContextMenuInfo menuInfo);
    }

    /** 부모가 자식에게 주는 크기 조건: 위 2비트가 방식, 나머지가 크기. */
    public static class MeasureSpec {
        public static final int UNSPECIFIED = 0;
        public static final int EXACTLY = 1 << 30;
        public static final int AT_MOST = 2 << 30;

        public static int makeMeasureSpec(int size, int mode) {
            return (size & 0x3FFFFFFF) | (mode & 0xC0000000);
        }

        public static int getMode(int measureSpec) {
            return measureSpec & 0xC0000000;
        }

        public static int getSize(int measureSpec) {
            return measureSpec & 0x3FFFFFFF;
        }
    }
}
