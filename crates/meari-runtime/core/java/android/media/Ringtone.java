/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.media;

import dev.meari.android.Host;

/** 벨소리. 메아리에는 아직 소리가 없어서 울리지 않는다. */
public class Ringtone {
    Ringtone() {
    }

    public void play() {
        Host.notice("Ringtone.play (소리는 아직 없음)");
    }

    public void stop() {
    }

    public boolean isPlaying() {
        return false;
    }

    public String getTitle(android.content.Context context) {
        return "";
    }

    public void setStreamType(int streamType) {
    }
}
