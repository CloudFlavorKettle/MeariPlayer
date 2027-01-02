/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.lang;

import java.util.ArrayList;

/**
 * 프로그램이 도는 환경. 메아리에서는: 스레드가 한 번에 하나만 돌아서 CPU는 1개라고 답하고,
 * 메모리에는 한도가 없다. 다른 프로그램을 실행하는 것(exec)과 기계어 부품 읽기(load)는 없다.
 */
public class Runtime {
    private static final Runtime THE_ONE = new Runtime();
    private final ArrayList<Thread> hooks = new ArrayList<Thread>();

    private Runtime() {
    }

    public static Runtime getRuntime() {
        return THE_ONE;
    }

    /** 스레드가 한 번에 하나만 돈다. */
    public int availableProcessors() {
        return 1;
    }

    /** 지금 객체들이 차지하는 크기의 어림값 (바이트). */
    private static native long nUsedBytes();

    public long totalMemory() {
        return nUsedBytes();
    }

    public long freeMemory() {
        return 0;
    }

    /** 한도가 없다. */
    public long maxMemory() {
        return Long.MAX_VALUE;
    }

    public void gc() {
        System.gc();
    }

    public void runFinalization() {
    }

    public void exit(int code) {
        System.exit(code);
    }

    public void halt(int code) {
        System.exit(code);
    }

    /** 끝날 때 돌릴 스레드: 받아 두기만 한다 (메아리는 끝날 때 이것들을 돌리지 않는다). */
    public void addShutdownHook(Thread hook) {
        if (hook == null) {
            throw new NullPointerException("hook == null");
        }
        synchronized (hooks) {
            if (hooks.contains(hook)) {
                throw new IllegalArgumentException("Hook already registered.");
            }
            hooks.add(hook);
        }
    }

    public boolean removeShutdownHook(Thread hook) {
        synchronized (hooks) {
            return hooks.remove(hook);
        }
    }

    public void load(String path) {
        throw new UnsatisfiedLinkError("메아리는 기계어 부품을 읽지 못합니다: " + path);
    }

    public void loadLibrary(String name) {
        throw new UnsatisfiedLinkError("메아리는 기계어 부품을 읽지 못합니다: " + name);
    }

    public Process exec(String command) throws java.io.IOException {
        throw new java.io.IOException("메아리는 다른 프로그램을 실행하지 못합니다: " + command);
    }

    public Process exec(String[] command) throws java.io.IOException {
        throw new java.io.IOException("메아리는 다른 프로그램을 실행하지 못합니다");
    }

    // 아래 셋은 가져오지 않은 AOSP 소스(System)가 컴파일될 때 찾는 모양이다.

    void load(String path, ClassLoader loader) {
        load(path);
    }

    void loadLibrary(String name, ClassLoader loader) {
        loadLibrary(name);
    }

    public static void runFinalizersOnExit(boolean run) {
    }
}
