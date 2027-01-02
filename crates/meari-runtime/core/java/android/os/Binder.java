/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/** 서비스가 자기에게 이어진 쪽에 건네는 것. 메아리에서는 같은 앱 안에서만 오간다. */
public class Binder implements IBinder {
    public static void flushPendingCommands() {
    }

    public Binder() {
    }

    public static final int getCallingPid() {
        return 1;
    }

    public static final int getCallingUid() {
        return 10000;
    }

    public static final long clearCallingIdentity() {
        return 0;
    }

    public static final void restoreCallingIdentity(long token) {
    }

    public boolean isBinderAlive() {
        return true;
    }

    public boolean pingBinder() {
        return true;
    }
}
