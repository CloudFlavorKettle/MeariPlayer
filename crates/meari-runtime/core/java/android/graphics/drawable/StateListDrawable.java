/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics.drawable;

import android.graphics.Canvas;
import android.graphics.Rect;

/**
 * 뷰의 상태(눌림, 골라짐 등)에 따라 다른 것을 그리는 묶음. 메아리의 뷰는 상태에 따라
 * 모습을 바꾸지 않으므로, 조건 없는 항목(없으면 마지막 항목)을 평소 모습으로 그린다.
 */
public class StateListDrawable extends Drawable {
    private final java.util.ArrayList<int[]> states = new java.util.ArrayList<int[]>();
    private final java.util.ArrayList<Drawable> drawables = new java.util.ArrayList<Drawable>();

    public void addState(int[] stateSet, Drawable drawable) {
        states.add(stateSet);
        drawables.add(drawable);
    }

    @Override
    public Drawable getCurrent() {
        Drawable last = null;
        for (int i = 0; i < drawables.size(); i++) {
            last = drawables.get(i);
            int[] wanted = states.get(i);
            boolean plain = true;
            // 음수는 "이 상태가 아닐 때"라는 조건이라 평소에 맞는다. enabled(0x0101009e)와
            // 창이 앞에 있음(0x0101009d)은 평소에 참이다.
            for (int j = 0; wanted != null && j < wanted.length; j++) {
                if (wanted[j] > 0 && wanted[j] != 0x0101009e && wanted[j] != 0x0101009d) {
                    plain = false;
                }
            }
            if (plain) {
                return last;
            }
        }
        return last;
    }

    @Override
    public boolean isStateful() {
        return true;
    }

    @Override
    public int getIntrinsicWidth() {
        Drawable current = getCurrent();
        return current == null ? -1 : current.getIntrinsicWidth();
    }

    @Override
    public int getIntrinsicHeight() {
        Drawable current = getCurrent();
        return current == null ? -1 : current.getIntrinsicHeight();
    }

    @Override
    public void draw(Canvas canvas) {
        Drawable current = getCurrent();
        if (current != null) {
            Rect bounds = getBounds();
            current.setBounds(bounds.left, bounds.top, bounds.right, bounds.bottom);
            current.draw(canvas);
        }
    }
}
