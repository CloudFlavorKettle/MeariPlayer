/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/** 실행 흐름을 기록하는 도구. 메아리에는 기록하는 곳이 없어 받기만 한다. */
public final class Trace {
    private Trace() {
    }

    public static boolean isEnabled() {
        return false;
    }

    public static void beginSection(String sectionName) {
    }

    public static void endSection() {
    }

    public static void beginAsyncSection(String methodName, int cookie) {
    }

    public static void endAsyncSection(String methodName, int cookie) {
    }

    public static void setCounter(String counterName, long counterValue) {
    }
}
