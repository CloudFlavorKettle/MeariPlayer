/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

import dev.meari.android.Host;

/** 클립보드. 이 컴퓨터(윈도우)의 클립보드와 이어진다: 글자만 주고받는다. */
public class ClipboardManager extends android.text.ClipboardManager {
    public interface OnPrimaryClipChangedListener {
        void onPrimaryClipChanged();
    }

    public void setPrimaryClip(ClipData clip) {
        CharSequence text = clip == null ? null : clip.getItemAt(0).getText();
        Host.setClipboard(text == null ? "" : text.toString());
    }

    public ClipData getPrimaryClip() {
        String text = Host.clipboard();
        return text == null ? null : ClipData.newPlainText(null, text);
    }

    /** 클립보드에 든 것의 설명: 글자가 들어 있으면 "평범한 글"이다. */
    public ClipDescription getPrimaryClipDescription() {
        if (Host.clipboard() == null) {
            return null;
        }
        return new ClipDescription(null, new String[] {ClipDescription.MIMETYPE_TEXT_PLAIN});
    }

    public boolean hasPrimaryClip() {
        return Host.clipboard() != null;
    }

    public void addPrimaryClipChangedListener(OnPrimaryClipChangedListener what) {
        Host.notice("ClipboardManager.addPrimaryClipChangedListener");
    }

    public void removePrimaryClipChangedListener(OnPrimaryClipChangedListener what) {
    }
}
