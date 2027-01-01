/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text;

import dev.meari.android.Host;

/** 옛 클립보드 API. 글자만 주고받는다. */
public class ClipboardManager {
    public CharSequence getText() {
        return Host.clipboard();
    }

    public void setText(CharSequence text) {
        Host.setClipboard(text == null ? "" : text.toString());
    }

    public boolean hasText() {
        String text = Host.clipboard();
        return text != null && text.length() > 0;
    }
}
