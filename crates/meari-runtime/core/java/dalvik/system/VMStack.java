/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dalvik.system;

/**
 * "누가 나를 불렀는가"를 묻는 곳. 가져온 AOSP 코드가 접근 검사에 쓴다. 메아리는 부른 쪽을 알려
 * 주지 못해 언제나 null이라고 답한다 (그 코드들은 null이면 검사를 건너뛴다).
 */
public final class VMStack {
    private VMStack() {
    }

    public static ClassLoader getCallingClassLoader() {
        return ClassLoader.getSystemClassLoader();
    }

    public static ClassLoader getClosestUserClassLoader() {
        return ClassLoader.getSystemClassLoader();
    }

    public static Class<?> getStackClass1() {
        return null;
    }

    public static Class<?> getStackClass2() {
        return null;
    }

    public static StackTraceElement[] getThreadStackTrace(Thread t) {
        return new StackTraceElement[0];
    }

    public static int fillStackTraceElements(Thread t, StackTraceElement[] elements) {
        return 0;
    }
}
