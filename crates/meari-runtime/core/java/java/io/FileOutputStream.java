/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 *
 * AOSP의 FileOutputStream은 리눅스 시스템 호출에 바로 기대므로 가져오지 않고, 공개된
 * API 설명에 맞춰 새로 썼다. getChannel()은 아직 없다.
 */
package java.io;

import dev.meari.runtime.HostFiles;

/**
 * 파일에 바이트를 쓰는 스트림. 파일이 없으면 만들고, append가 아니면 내용을 비우고 시작한다.
 */
public class FileOutputStream extends OutputStream {
    private final FileDescriptor fd;

    public FileOutputStream(File file) throws FileNotFoundException {
        this(file, false);
    }

    /** append가 true이면 원래 내용 뒤에 이어 쓴다. */
    public FileOutputStream(File file, boolean append) throws FileNotFoundException {
        if (file == null) {
            throw new NullPointerException("file == null");
        }
        fd = new FileDescriptor();
        fd.handle = HostFiles.open(file.getPath(), append ? HostFiles.APPEND : HostFiles.WRITE);
    }

    /** 이미 열려 있는 파일을 함께 쓴다. */
    public FileOutputStream(FileDescriptor fd) {
        if (fd == null) {
            throw new NullPointerException("fd == null");
        }
        this.fd = fd;
    }

    public FileOutputStream(String path) throws FileNotFoundException {
        this(path, false);
    }

    public FileOutputStream(String path, boolean append) throws FileNotFoundException {
        this(new File(path), append);
    }

    @Override
    public void close() throws IOException {
        HostFiles.close(fd.handle);
        fd.handle = 0;
    }

    private java.nio.channels.FileChannel channel;

    /** 이 스트림 위에 얹힌 파일 채널 (차례로 쓰기만 한다). */
    public java.nio.channels.FileChannel getChannel() {
        if (channel == null) {
            channel = new java.nio.channels.FileChannel(null, this);
        }
        return channel;
    }

    public final FileDescriptor getFD() throws IOException {
        return fd;
    }

    @Override
    public void write(byte[] buffer, int byteOffset, int byteCount) throws IOException {
        HostFiles.write(fd.handle, buffer, byteOffset, byteCount);
    }

    @Override
    public void write(int oneByte) throws IOException {
        HostFiles.write(fd.handle, new byte[] {(byte) oneByte}, 0, 1);
    }
}
