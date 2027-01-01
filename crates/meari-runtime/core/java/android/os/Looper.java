/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/**
 * 쪽지를 차례로 꺼내 처리하는 줄. 메아리에는 main 스레드의 줄 하나만 있고, 런타임이 돌린다.
 */
public final class Looper {
    private static final Looper MAIN = new Looper();

    private Looper() {
    }

    public static Looper getMainLooper() {
        return MAIN;
    }

    /** 지금 스레드의 줄. main이 아닌 스레드에는 줄이 없다. */
    public static Looper myLooper() {
        return dev.meari.android.Host.onMainThread() ? MAIN : null;
    }

    /** main이 아닌 스레드에 줄을 만드는 것은 아직 없다 (부르면 이름을 담은 오류로 멈춘다). */
    public static native void prepare();

    public static native void loop();

    public Thread getThread() {
        return dev.meari.android.Host.onMainThread() ? Thread.currentThread() : null;
    }
}
