/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 *
 * 열린 파일을 읽고 쓰는 밑바닥. 메서드는 모두 런타임(Rust)이 구현한다.
 */
package dev.meari.runtime;

import java.io.FileNotFoundException;
import java.io.IOException;

/** 앱이 직접 쓰는 클래스가 아니다. java.io의 파일 클래스들이 쓴다. */
public final class HostFiles {
    public static final int READ = 0, WRITE = 1, APPEND = 2;

    private HostFiles() {
    }

    /** 파일을 열어 핸들(1 이상)을 돌려준다. */
    public static native int open(String path, int mode) throws FileNotFoundException;

    /** 읽은 바이트 수. 파일 끝이면 -1. */
    public static native int read(int handle, byte[] buffer, int offset, int count)
            throws IOException;

    public static native void write(int handle, byte[] buffer, int offset, int count)
            throws IOException;

    /** 실제로 건너뛴 바이트 수. */
    public static native long skip(int handle, long count) throws IOException;

    /** 파일 끝까지 남은 바이트 수. */
    public static native int available(int handle) throws IOException;

    /** 쓴 내용을 디스크까지 내려보낸다. */
    public static native void sync(int handle) throws IOException;

    public static native void close(int handle);
}
