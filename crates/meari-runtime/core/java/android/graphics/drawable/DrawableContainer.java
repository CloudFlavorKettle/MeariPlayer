/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable;

import android.graphics.Canvas;

/**
 * 그릴 것 여럿 가운데 하나를 골라 그리는 것의 바탕. 메아리의 그릴 것들은 이것을 물려받지
 * 않는다: 앱이 가져온 부품이 종류를 가릴 때(instanceof)와 물려받을 때를 위해 있다.
 */
public class DrawableContainer extends Drawable {
    private Drawable current;

    /** 그릴 것들을 담는 틀. */
    public abstract static class DrawableContainerState extends ConstantState {
        private final java.util.ArrayList<Drawable> children = new java.util.ArrayList<Drawable>();

        public final int addChild(Drawable dr) {
            children.add(dr);
            return children.size() - 1;
        }

        public final int getChildCount() {
            return children.size();
        }

        public final Drawable[] getChildren() {
            return children.toArray(new Drawable[children.size()]);
        }

        public final Drawable getChild(int index) {
            return index >= 0 && index < children.size() ? children.get(index) : null;
        }

        public int getChangingConfigurations() {
            return 0;
        }

        public boolean isConstantSize() {
            return false;
        }

        public boolean canConstantState() {
            return false;
        }
    }

    private DrawableContainerState state;

    protected void setConstantState(DrawableContainerState state) {
        this.state = state;
    }

    public boolean selectDrawable(int index) {
        Drawable next = state == null ? null : state.getChild(index);
        if (next == current) {
            return false;
        }
        current = next;
        invalidateSelf();
        return true;
    }

    public Drawable getCurrent() {
        return current;
    }

    public void draw(Canvas canvas) {
        if (current != null) {
            current.setBounds(getBounds());
            current.draw(canvas);
        }
    }

    public int getIntrinsicWidth() {
        return current == null ? -1 : current.getIntrinsicWidth();
    }

    public int getIntrinsicHeight() {
        return current == null ? -1 : current.getIntrinsicHeight();
    }

    public void setEnterFadeDuration(int ms) {
    }

    public void setExitFadeDuration(int ms) {
    }
}
