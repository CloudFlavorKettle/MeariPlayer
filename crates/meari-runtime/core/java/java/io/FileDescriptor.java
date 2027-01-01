/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 *
 * AOSP의 FileDescriptor는 리눅스의 파일 번호를 직접 다루므로 가져오지 않고, 공개된
 * API 설명에 맞춰 새로 썼다.
 */
package java.io;

import dev.meari.runtime.HostFiles;

/**
 * 열려 있는 파일 하나를 가리킨다. 스트림의 getFD()로 얻는다.
 */
public final class FileDescriptor {
    /**
     * 표준 입력·출력·오류. 메아리에서는 아직 어디에도 이어져 있지 않다 (valid()가 false).
     * 화면 출력은 System.out과 System.err을 쓴다.
     */
    public static final FileDescriptor in = new FileDescriptor();
    public static final FileDescriptor out = new FileDescriptor();
    public static final FileDescriptor err = new FileDescriptor();

    /** 런타임의 파일 핸들. 열려 있지 않으면 0. */
    int handle;

    public FileDescriptor() {
    }

    /** 쓴 내용이 디스크에 실제로 기록되도록 한다. */
    public void sync() throws SyncFailedException {
        try {
            HostFiles.sync(handle);
        } catch (IOException e) {
            throw new SyncFailedException(e.getMessage());
        }
    }

    /** 열려 있는 파일을 가리키는가. */
    public boolean valid() {
        return handle != 0;
    }

    @Override
    public String toString() {
        return "FileDescriptor[" + handle + "]";
    }
}
