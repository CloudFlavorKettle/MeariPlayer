package dev.meari.stack;

import android.content.Context;
import android.util.AttributeSet;
import android.view.View;
import android.widget.Button;
import android.widget.GridLayout;

/**
 * 단추판: 격자 배치를 물려받아, 자기 크기를 잴 때(onMeasure) 단추들의 크기를 너비에 맞춰
 * 정한다. 한 칸은 너비의 1/4이고, 여러 칸을 차지하는 단추는 그만큼 크다.
 */
public class KeyGrid extends GridLayout {
    /** 크기를 잰 횟수 (테스트가 onMeasure가 불렸는지 본다). */
    static int measured;

    public KeyGrid(Context context, AttributeSet attrs) {
        super(context, attrs);
    }

    @Override
    protected void onMeasure(int widthSpec, int heightSpec) {
        measured++;
        int cell = View.MeasureSpec.getSize(widthSpec) / 4;
        for (int i = 0; i < getChildCount(); i++) {
            Button key = (Button) getChildAt(i);
            Object tag = key.getTag();
            key.setWidth("0".equals(tag) ? cell * 2 : cell);
            key.setHeight("push".equals(tag) ? cell : cell / 2);
        }
        super.onMeasure(widthSpec, heightSpec);
    }
}
