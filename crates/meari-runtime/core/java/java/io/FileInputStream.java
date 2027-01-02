/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 *
 * AOSP의 FileInputStream은 리눅스 시스템 호출에 바로 기대므로 가져오지 않고, 공개된
 * API 설명에 맞춰 새로 썼다. getChannel()은 아직 없다.
 */
package java.io;

import dev.meari.runtime.HostFiles;

/**
 * 파일에서 바이트를 읽는 스트림.
 */
public class FileInputStream extends InputStream {
    private final FileDescriptor fd;

    /** 파일이 없거나 폴더이거나 읽을 수 없으면 FileNotFoundException. */
    public FileInputStream(File file) throws FileNotFoundException {
        if (file == null) {
            throw new NullPointerException("file == null");
        }
        fd = new FileDescriptor();
        fd.handle = HostFiles.open(file.getPath(), HostFiles.READ);
    }

    /** 이미 열려 있는 파일을 함께 쓴다. */
    public FileInputStream(FileDescriptor fd) {
        if (fd == null) {
            throw new NullPointerException("fd == null");
        }
        this.fd = fd;
    }

    public FileInputStream(String path) throws FileNotFoundException {
        this(new File(path));
    }

    @Override
    public int available() throws IOException {
        return HostFiles.available(fd.handle);
    }

    @Override
    public void close() throws IOException {
        HostFiles.close(fd.handle);
        fd.handle = 0;
    }

    private java.nio.channels.FileChannel channel;

    /** 이 스트림 위에 얹힌 파일 채널 (차례로 읽기만 한다). */
    public java.nio.channels.FileChannel getChannel() {
        if (channel == null) {
            channel = new java.nio.channels.FileChannel(this, null);
        }
        return channel;
    }

    public final FileDescriptor getFD() throws IOException {
        return fd;
    }

    @Override
    public int read() throws IOException {
        byte[] one = new byte[1];
        return HostFiles.read(fd.handle, one, 0, 1) == -1 ? -1 : one[0] & 0xff;
    }

    @Override
    public int read(byte[] buffer, int byteOffset, int byteCount) throws IOException {
        return HostFiles.read(fd.handle, buffer, byteOffset, byteCount);
    }

    @Override
    public long skip(long byteCount) throws IOException {
        if (byteCount < 0) {
            throw new IOException("byteCount < 0: " + byteCount);
        }
        return HostFiles.skip(fd.handle, byteCount);
    }
}
