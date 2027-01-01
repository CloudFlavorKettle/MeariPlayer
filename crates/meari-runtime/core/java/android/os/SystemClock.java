/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

import dev.meari.android.Host;

/** 기기가 켜진 뒤 흐른 시간. 메아리에서는 앱이 시작한 뒤 흐른 시간이다. */
public final class SystemClock {
    private SystemClock() {
    }

    public static long uptimeMillis() {
        return Host.uptimeMillis();
    }

    public static long elapsedRealtime() {
        return Host.uptimeMillis();
    }

    public static long elapsedRealtimeNanos() {
        return System.nanoTime();
    }

    public static long currentThreadTimeMillis() {
        return Host.uptimeMillis();
    }

    /** Thread.sleep과 같지만 중간에 깨워도 예외를 내지 않는다. */
    public static void sleep(long millis) {
        try {
            Thread.sleep(millis);
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
        }
    }
}
