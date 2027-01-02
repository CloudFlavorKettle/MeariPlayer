/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

/** 글자 뷰 둘을 번갈아 보여 주는 틀. */
public class TextSwitcher extends ViewSwitcher {
    public TextSwitcher(android.content.Context context) {
        super(context);
    }

    public TextSwitcher(android.content.Context context, android.util.AttributeSet attrs) {
        super(context, attrs);
    }

    /** 다음 글자 뷰에 글을 적고 그것을 보인다. */
    public void setText(CharSequence text) {
        TextView next = (TextView) getNextView();
        next.setText(text);
        showNext();
    }

    public void setCurrentText(CharSequence text) {
        ((TextView) getCurrentView()).setText(text);
    }
}
