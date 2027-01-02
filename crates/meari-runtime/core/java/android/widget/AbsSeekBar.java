/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.util.AttributeSet;

public abstract class AbsSeekBar extends ProgressBar {
    public AbsSeekBar(Context context) {
        super(context);
    }

    public AbsSeekBar(Context context, AttributeSet attrs) {
        super(context, attrs);
    }

    public AbsSeekBar(Context context, AttributeSet attrs, int defStyle) {
        super(context, attrs, defStyle);
    }

    /** 손잡이에 색 입히기: 받기만 한다. */
    public void setThumbTintList(android.content.res.ColorStateList tint) {
    }

    private android.graphics.drawable.Drawable thumb;

    /** 손잡이 그림: 기억만 한다 (메아리의 손잡이는 언제나 같은 모양이다). */
    public void setThumb(android.graphics.drawable.Drawable thumb) {
        this.thumb = thumb;
    }

    public android.graphics.drawable.Drawable getThumb() {
        return thumb;
    }

    public void setThumbOffset(int offset) {
    }

    public void setKeyProgressIncrement(int increment) {
    }
}
