/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.content.Intent;
import android.os.IBinder;

/**
 * 맡은 일(Intent)을 하나씩 다른 스레드에서 하고, 다 하면 스스로 끝나는 서비스.
 */
public abstract class IntentService extends Service {
    private final String name;
    private int pending;

    public IntentService(String name) {
        this.name = name;
    }

    public void setIntentRedelivery(boolean enabled) {
    }

    @Override
    public void onStart(final Intent intent, final int startId) {
        synchronized (this) {
            pending++;
        }
        new Thread(new Runnable() {
            @Override
            public void run() {
                // 폰에서처럼 한 번에 하나씩 한다.
                synchronized (IntentService.this) {
                    onHandleIntent(intent);
                    pending--;
                    if (pending == 0) {
                        stopSelf();
                    }
                }
            }
        }, "IntentService[" + name + "]").start();
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        onStart(intent, startId);
        return START_NOT_STICKY;
    }

    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }

    protected abstract void onHandleIntent(Intent intent);
}
