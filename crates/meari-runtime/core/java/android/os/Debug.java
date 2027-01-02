/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/** 디버깅 도구들. 메아리에는 디버거가 없다. */
public final class Debug {
    private Debug() {
    }

    public static boolean isDebuggerConnected() {
        return false;
    }

    public static boolean waitingForDebugger() {
        return false;
    }

    public static void waitForDebugger() {
    }

    public static long getNativeHeapSize() {
        return 0;
    }

    public static long getNativeHeapAllocatedSize() {
        return 0;
    }

    public static long getNativeHeapFreeSize() {
        return 0;
    }

    public static void startMethodTracing() {
    }

    public static void startMethodTracing(String traceName) {
    }

    public static void stopMethodTracing() {
    }
}
