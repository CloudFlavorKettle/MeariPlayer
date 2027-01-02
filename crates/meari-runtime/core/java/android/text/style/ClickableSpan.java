/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.style;

import android.text.TextPaint;
import android.view.View;

/**
 * 누를 수 있는 글. 메아리에서는 밑줄과 링크 색으로 보이지만 눌러도 onClick이 불리지 않는다
 * (글의 어느 글자가 눌렸는지 찾는 일이 아직 없다).
 */
public abstract class ClickableSpan extends CharacterStyle implements UpdateAppearance {
    public abstract void onClick(View widget);

    @Override
    public void updateDrawState(TextPaint ds) {
        ds.setColor(ds.linkColor);
        ds.setUnderlineText(true);
    }
}
