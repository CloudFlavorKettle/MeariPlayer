/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.util.AttributeSet;
import dev.meari.android.Host;

/** 글자 대신 그림이 있는 버튼. */
public class ImageButton extends ImageView {
    public ImageButton(Context context) {
        super(context);
        look();
    }

    public ImageButton(Context context, AttributeSet attrs) {
        super(context, attrs);
        look();
    }

    public ImageButton(Context context, AttributeSet attrs, int defStyle) {
        this(context, attrs);
    }

    private void look() {
        if (getBackground() == null) {
            setBackgroundColor(Host.buttonColor());
        }
        setScaleType(ScaleType.CENTER_INSIDE);
        if (getMinimumHeight() < 48) {
            setMinimumHeight(48);
        }
        if (getMinimumWidth() < 48) {
            setMinimumWidth(48);
        }
    }
}
