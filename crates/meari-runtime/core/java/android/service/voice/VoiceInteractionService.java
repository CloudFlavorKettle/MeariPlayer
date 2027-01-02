/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.service.voice;

import android.app.Service;
import android.content.Intent;
import android.os.IBinder;

/** 폰의 음성 도우미가 되는 서비스. 메아리에는 음성 도우미 자리가 없어 불리지 않는다. */
public class VoiceInteractionService extends Service {
    public static final String SERVICE_INTERFACE = "android.service.voice.VoiceInteractionService";
    public static final String SERVICE_META_DATA = "android.voice_interaction";

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }

    public void onReady() {
    }

    public void onShutdown() {
    }

    public void showSession(android.os.Bundle args, int flags) {
    }
}
