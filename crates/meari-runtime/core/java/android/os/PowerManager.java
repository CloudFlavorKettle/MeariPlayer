/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

import dev.meari.android.Host;

/**
 * 전원: 화면과 기기를 깨워 두는 일. 컴퓨터에서는 앱이 돌고 있는 동안 기기가 잠들지 않으므로
 * 깨워 두라는 말(WakeLock)은 기억만 한다.
 */
public final class PowerManager {
    public static final int PARTIAL_WAKE_LOCK = 1;
    public static final int SCREEN_DIM_WAKE_LOCK = 6;
    public static final int SCREEN_BRIGHT_WAKE_LOCK = 10;
    public static final int FULL_WAKE_LOCK = 26;
    public static final int PROXIMITY_SCREEN_OFF_WAKE_LOCK = 32;
    public static final int ACQUIRE_CAUSES_WAKEUP = 0x10000000;
    public static final int ON_AFTER_RELEASE = 0x20000000;

    public final class WakeLock {
        private int held;
        private boolean counted = true;

        WakeLock() {
        }

        public void setReferenceCounted(boolean value) {
            counted = value;
        }

        public void acquire() {
            held = counted ? held + 1 : 1;
        }

        public void acquire(long timeout) {
            acquire();
        }

        public void release() {
            if (held <= 0) {
                if (counted) {
                    throw new RuntimeException("WakeLock under-locked");
                }
                return;
            }
            held = counted ? held - 1 : 0;
        }

        public void release(int flags) {
            release();
        }

        public boolean isHeld() {
            return held > 0;
        }
    }

    public WakeLock newWakeLock(int levelAndFlags, String tag) {
        Host.notice("PowerManager.newWakeLock (컴퓨터는 앱이 도는 동안 잠들지 않음)");
        return new WakeLock();
    }

    public boolean isInteractive() {
        return true;
    }

    public boolean isScreenOn() {
        return true;
    }

    public boolean isPowerSaveMode() {
        return false;
    }

    public boolean isDeviceIdleMode() {
        return false;
    }

    public boolean isIgnoringBatteryOptimizations(String packageName) {
        return true;
    }
}
