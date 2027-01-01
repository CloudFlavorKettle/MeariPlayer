/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 *
 * 바깥 클래스는 런타임이 Rust로 구현한다. 이 파일에서는 안쪽 클래스들만 core.dex에
 * 들어가고, 바깥 클래스는 컴파일을 위한 빈 껍데기다.
 */
package android.widget;

public class RelativeLayout extends android.view.ViewGroup {
    public static final int TRUE = -1;

    public static class LayoutParams extends android.view.ViewGroup.MarginLayoutParams {
        /** 규칙들. 자리는 RelativeLayout.LEFT_OF 등이고, 값은 기준 뷰의 번호(또는 TRUE). */
        private int[] rules = new int[22];
        public boolean alignWithParent;

        public LayoutParams(int width, int height) {
            super(width, height);
        }

        public LayoutParams(android.view.ViewGroup.LayoutParams source) {
            super(source);
        }

        public LayoutParams(android.view.ViewGroup.MarginLayoutParams source) {
            super(source);
        }

        public LayoutParams(android.content.Context context, android.util.AttributeSet attrs) {
            super(context, attrs);
        }

        public void addRule(int verb) {
            rules[verb] = TRUE;
        }

        public void addRule(int verb, int anchor) {
            rules[verb] = anchor;
        }

        public void removeRule(int verb) {
            rules[verb] = 0;
        }

        public int[] getRules() {
            return rules;
        }
    }
}
