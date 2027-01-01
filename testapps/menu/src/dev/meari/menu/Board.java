package dev.meari.menu;

import android.content.Context;
import android.util.AttributeSet;
import android.view.View;

/** 화면 XML에 이름으로 적혀 있는, 앱이 만든 뷰. */
public class Board extends View {
    /** 생성자가 끝났을 때 XML의 속성이 이미 적용되어 있었는가. */
    final boolean hadIdInConstructor;

    public Board(Context context, AttributeSet attrs) {
        super(context, attrs);
        hadIdInConstructor = getId() == R.id.board;
    }
}
