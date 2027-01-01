/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.media.audiofx;

import dev.meari.android.Host;

/** 소리를 더 크게 하는 효과. 메아리에는 없다: 받아 주기만 하고 소리는 그대로다. */
public class LoudnessEnhancer {
    private boolean enabled;

    public LoudnessEnhancer(int audioSession) {
        Host.notice("LoudnessEnhancer (소리를 키우는 효과는 없음)");
    }

    public void setTargetGain(int gainmB) {
    }

    public float getTargetGain() {
        return 0f;
    }

    public int setEnabled(boolean enabled) {
        this.enabled = enabled;
        return 0;
    }

    public boolean getEnabled() {
        return enabled;
    }

    public void release() {
    }
}
