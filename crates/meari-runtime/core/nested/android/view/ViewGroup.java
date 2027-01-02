/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 *
 * 바깥 클래스는 런타임이 Rust로 구현한다. 이 파일에서는 안쪽 클래스들만 core.dex에
 * 들어가고, 바깥 클래스는 컴파일을 위한 빈 껍데기다.
 */
package android.view;

public class ViewGroup extends View {
    /** 자식이 붙고 떨어질 때 알려 달라고 맡기는 것. */
    public interface OnHierarchyChangeListener {
        void onChildViewAdded(View parent, View child);

        void onChildViewRemoved(View parent, View child);
    }

    /** 뷰가 부모에게 바라는 크기. */
    public static class LayoutParams {
        public static final int FILL_PARENT = -1;
        public static final int MATCH_PARENT = -1;
        public static final int WRAP_CONTENT = -2;

        public int width;
        public int height;

        public LayoutParams(int width, int height) {
            this.width = width;
            this.height = height;
        }

        public LayoutParams(LayoutParams source) {
            this.width = source.width;
            this.height = source.height;
        }

        public LayoutParams(android.content.Context context, android.util.AttributeSet attrs) {
            int[] values = dev.meari.android.Host.layoutAttrs(attrs);
            this.width = values[0];
            this.height = values[1];
        }
    }

    /** 바깥 여백이 있는 것. */
    public static class MarginLayoutParams extends LayoutParams {
        public int leftMargin;
        public int topMargin;
        public int rightMargin;
        public int bottomMargin;

        public MarginLayoutParams(int width, int height) {
            super(width, height);
        }

        public MarginLayoutParams(LayoutParams source) {
            super(source);
        }

        public MarginLayoutParams(MarginLayoutParams source) {
            super(source);
            leftMargin = source.leftMargin;
            topMargin = source.topMargin;
            rightMargin = source.rightMargin;
            bottomMargin = source.bottomMargin;
        }

        public MarginLayoutParams(android.content.Context context, android.util.AttributeSet attrs) {
            super(context, attrs);
            int[] values = dev.meari.android.Host.layoutAttrs(attrs);
            leftMargin = values[2];
            topMargin = values[3];
            rightMargin = values[4];
            bottomMargin = values[5];
        }

        // 메아리는 글을 왼쪽에서 오른쪽으로만 놓으므로 시작이 왼쪽, 끝이 오른쪽이다.
        public void setMarginStart(int start) {
            leftMargin = start;
        }

        public int getMarginStart() {
            return leftMargin;
        }

        public void setMarginEnd(int end) {
            rightMargin = end;
        }

        public int getMarginEnd() {
            return rightMargin;
        }

        public void setMargins(int left, int top, int right, int bottom) {
            leftMargin = left;
            topMargin = top;
            rightMargin = right;
            bottomMargin = bottom;
        }
    }
}
