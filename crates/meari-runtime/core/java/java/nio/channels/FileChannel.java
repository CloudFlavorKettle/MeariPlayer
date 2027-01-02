/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.nio.channels;

import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.nio.ByteBuffer;
import java.nio.channels.spi.AbstractInterruptibleChannel;

/**
 * 파일을 읽고 쓰는 길 (`FileInputStream.getChannel`, `FileOutputStream.getChannel`). 메아리의
 * 것은 그 스트림 위에 얹힌 것이라 앞에서부터 차례로만 읽고 쓴다: 자리를 옮기기, 메모리에
 * 펼치기(map), 크기 줄이기는 없고 IOException이다.
 */
public class FileChannel extends AbstractInterruptibleChannel implements ByteChannel {
    private final InputStream in;
    private final OutputStream out;
    private long position;

    /** 런타임의 스트림이 만든다: 읽는 쪽이거나 쓰는 쪽 하나만 있다. */
    public FileChannel(InputStream in, OutputStream out) {
        this.in = in;
        this.out = out;
    }

    private void checkOpen() throws IOException {
        if (!isOpen()) {
            throw new ClosedChannelException();
        }
    }

    @Override
    public int read(ByteBuffer buffer) throws IOException {
        checkOpen();
        if (in == null) {
            throw new NonReadableChannelException();
        }
        int want = buffer.remaining();
        if (want == 0) {
            return 0;
        }
        byte[] bytes = new byte[Math.min(want, 65536)];
        int count = in.read(bytes, 0, bytes.length);
        if (count <= 0) {
            return count;
        }
        buffer.put(bytes, 0, count);
        position += count;
        return count;
    }

    public long read(ByteBuffer[] buffers) throws IOException {
        long total = 0;
        for (int i = 0; i < buffers.length; i++) {
            while (buffers[i].hasRemaining()) {
                int count = read(buffers[i]);
                if (count < 0) {
                    return total == 0 ? -1 : total;
                }
                if (count == 0) {
                    return total;
                }
                total += count;
            }
        }
        return total;
    }

    @Override
    public int write(ByteBuffer buffer) throws IOException {
        checkOpen();
        if (out == null) {
            throw new NonWritableChannelException();
        }
        int count = buffer.remaining();
        byte[] bytes = new byte[count];
        buffer.get(bytes);
        out.write(bytes, 0, count);
        position += count;
        return count;
    }

    public long write(ByteBuffer[] buffers) throws IOException {
        long total = 0;
        for (int i = 0; i < buffers.length; i++) {
            total += write(buffers[i]);
        }
        return total;
    }

    public long position() throws IOException {
        checkOpen();
        return position;
    }

    public FileChannel position(long newPosition) throws IOException {
        checkOpen();
        if (newPosition == position) {
            return this;
        }
        if (in != null && newPosition > position) {
            long skipped = in.skip(newPosition - position);
            position += skipped;
            return this;
        }
        throw new IOException("메아리의 파일 채널은 자리를 뒤로 옮기지 못합니다");
    }

    /** 파일의 크기: 읽는 쪽은 읽은 만큼과 남은 만큼, 쓰는 쪽은 이 길로 쓴 만큼이다. */
    public long size() throws IOException {
        checkOpen();
        return in != null ? position + in.available() : position;
    }

    /**
     * 파일의 한 부분을 메모리에 잇기. 메아리는 읽기만 되는 것(READ_ONLY·PRIVATE)을 그 부분을 읽어
     * 들인 바이트들로 준다 (지금 자리가 position일 때만. 읽은 만큼 자리가 나아간다).
     */
    public java.nio.MappedByteBuffer map(MapMode mode, long position, long size)
            throws IOException {
        checkOpen();
        if (in == null || mode == MapMode.READ_WRITE) {
            throw new IOException("메아리의 파일 채널은 쓰는 쪽을 메모리에 잇지 못합니다");
        }
        if (size < 0 || size > Integer.MAX_VALUE || position < 0) {
            throw new IllegalArgumentException("position=" + position + " size=" + size);
        }
        position(position);
        byte[] data = new byte[(int) size];
        int filled = 0;
        while (filled < data.length) {
            int count = in.read(data, filled, data.length - filled);
            if (count <= 0) {
                break;
            }
            filled += count;
        }
        this.position += filled;
        return new java.nio.MappedByteBuffer(data);
    }

    public FileChannel truncate(long size) throws IOException {
        throw new IOException("메아리의 파일 채널은 크기를 줄이지 못합니다");
    }

    public void force(boolean metaData) throws IOException {
        checkOpen();
        if (out != null) {
            out.flush();
        }
    }

    /** 이 파일의 지금 자리부터 count만큼을 target에 쓴다 (position이 지금 자리일 때만). */
    public long transferTo(long from, long count, WritableByteChannel target)
            throws IOException {
        checkOpen();
        if (in == null) {
            throw new NonReadableChannelException();
        }
        position(from);
        long done = 0;
        ByteBuffer buffer = ByteBuffer.allocate(8192);
        while (done < count) {
            buffer.clear();
            buffer.limit((int) Math.min(8192, count - done));
            int got = read(buffer);
            if (got <= 0) {
                break;
            }
            buffer.flip();
            while (buffer.hasRemaining()) {
                target.write(buffer);
            }
            done += got;
        }
        return done;
    }

    /** source에서 count만큼을 읽어 이 파일의 지금 자리에 쓴다 (position이 지금 자리일 때만). */
    public long transferFrom(ReadableByteChannel source, long at, long count)
            throws IOException {
        checkOpen();
        if (out == null) {
            throw new NonWritableChannelException();
        }
        if (at != position) {
            throw new IOException("메아리의 파일 채널은 자리를 옮겨 쓰지 못합니다");
        }
        long done = 0;
        ByteBuffer buffer = ByteBuffer.allocate(8192);
        while (done < count) {
            buffer.clear();
            buffer.limit((int) Math.min(8192, count - done));
            int got = source.read(buffer);
            if (got <= 0) {
                break;
            }
            buffer.flip();
            write(buffer);
            done += got;
        }
        return done;
    }

    private final class Lock extends FileLock {
        private boolean valid = true;

        Lock(long position, long size, boolean shared) {
            super(FileChannel.this, position, size, shared);
        }

        @Override
        public boolean isValid() {
            return valid && isOpen();
        }

        @Override
        public void release() {
            valid = false;
        }
    }

    public final FileLock lock() throws IOException {
        return lock(0, Long.MAX_VALUE, false);
    }

    public FileLock lock(long from, long size, boolean shared) throws IOException {
        checkOpen();
        return new Lock(from, size, shared);
    }

    public final FileLock tryLock() throws IOException {
        return tryLock(0, Long.MAX_VALUE, false);
    }

    public FileLock tryLock(long from, long size, boolean shared) throws IOException {
        return lock(from, size, shared);
    }

    @Override
    protected void implCloseChannel() throws IOException {
        if (in != null) {
            in.close();
        }
        if (out != null) {
            out.close();
        }
    }

    /** 파일을 메모리에 잇는 방식의 이름. */
    public static class MapMode {
        public static final MapMode PRIVATE = new MapMode("PRIVATE");
        public static final MapMode READ_ONLY = new MapMode("READ_ONLY");
        public static final MapMode READ_WRITE = new MapMode("READ_WRITE");

        private final String name;

        private MapMode(String name) {
            this.name = name;
        }

        @Override
        public String toString() {
            return name;
        }
    }
}
