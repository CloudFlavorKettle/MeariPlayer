/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.nio;

/**
 * 바이트들을 담아 두고 차례로 읽고 쓰는 것. 메아리의 것은 자바 배열 위에 놓인 것뿐이다
 * (allocate, wrap). 운영체제의 메모리에 놓는 것(allocateDirect)도 같은 것으로 답한다.
 * 다른 모양으로 보기(asIntBuffer 등)는 없다.
 */
public class ByteBuffer extends Buffer implements Comparable<ByteBuffer> {
    private final byte[] data;
    private final int offset;
    private boolean big = true;

    private ByteBuffer(byte[] data, int offset, int capacity) {
        super(capacity);
        this.data = data;
        this.offset = offset;
    }

    public static ByteBuffer allocate(int capacity) {
        if (capacity < 0) {
            throw new IllegalArgumentException("capacity < 0: " + capacity);
        }
        return new ByteBuffer(new byte[capacity], 0, capacity);
    }

    public static ByteBuffer allocateDirect(int capacity) {
        return allocate(capacity);
    }

    public static ByteBuffer wrap(byte[] array) {
        return new ByteBuffer(array, 0, array.length);
    }

    public static ByteBuffer wrap(byte[] array, int start, int byteCount) {
        if (start < 0 || byteCount < 0 || start > array.length - byteCount) {
            throw new IndexOutOfBoundsException();
        }
        ByteBuffer buffer = new ByteBuffer(array, 0, array.length);
        buffer.position = start;
        buffer.limit = start + byteCount;
        return buffer;
    }

    @Override
    public final byte[] array() {
        return data;
    }

    @Override
    public final int arrayOffset() {
        return offset;
    }

    @Override
    public final boolean hasArray() {
        return true;
    }

    @Override
    public boolean isDirect() {
        return false;
    }

    @Override
    public boolean isReadOnly() {
        return false;
    }

    // 요즘 자바로 만든 앱은 이 메서드들이 ByteBuffer를 돌려주는 것으로 알고 부른다
    // (옛 자바로 만든 앱은 Buffer를 돌려주는 것으로 부른다. 둘 다 된다).
    @Override
    public ByteBuffer position(int newPosition) {
        super.position(newPosition);
        return this;
    }

    @Override
    public ByteBuffer limit(int newLimit) {
        super.limit(newLimit);
        return this;
    }

    @Override
    public ByteBuffer clear() {
        super.clear();
        return this;
    }

    @Override
    public ByteBuffer flip() {
        super.flip();
        return this;
    }

    @Override
    public ByteBuffer rewind() {
        super.rewind();
        return this;
    }

    @Override
    public ByteBuffer mark() {
        super.mark();
        return this;
    }

    @Override
    public ByteBuffer reset() {
        super.reset();
        return this;
    }

    public final ByteOrder order() {
        return big ? ByteOrder.BIG_ENDIAN : ByteOrder.LITTLE_ENDIAN;
    }

    public final ByteBuffer order(ByteOrder byteOrder) {
        big = byteOrder != ByteOrder.LITTLE_ENDIAN;
        return this;
    }

    /** 차례로 쓸 자리 `count`칸을 잡고 그 첫 자리를 돌려준다. */
    private int take(int count, boolean writing) {
        if (limit - position < count) {
            if (writing) {
                throw new BufferOverflowException();
            }
            throw new BufferUnderflowException();
        }
        int at = position;
        position += count;
        return offset + at;
    }

    private int at(int index, int count) {
        if (index < 0 || index > limit - count) {
            throw new IndexOutOfBoundsException("index=" + index + ", limit=" + limit);
        }
        return offset + index;
    }

    private long read(int at, int count) {
        long value = 0;
        for (int i = 0; i < count; i++) {
            int shift = big ? (count - 1 - i) * 8 : i * 8;
            value |= (data[at + i] & 0xFFL) << shift;
        }
        return value;
    }

    private void write(int at, int count, long value) {
        for (int i = 0; i < count; i++) {
            int shift = big ? (count - 1 - i) * 8 : i * 8;
            data[at + i] = (byte) (value >>> shift);
        }
    }

    public byte get() {
        return data[take(1, false)];
    }

    public byte get(int index) {
        return data[at(index, 1)];
    }

    public ByteBuffer get(byte[] dst) {
        return get(dst, 0, dst.length);
    }

    public ByteBuffer get(byte[] dst, int dstOffset, int byteCount) {
        if (dstOffset < 0 || byteCount < 0 || dstOffset > dst.length - byteCount) {
            throw new IndexOutOfBoundsException();
        }
        System.arraycopy(data, take(byteCount, false), dst, dstOffset, byteCount);
        return this;
    }

    public ByteBuffer put(byte b) {
        data[take(1, true)] = b;
        return this;
    }

    public ByteBuffer put(int index, byte b) {
        data[at(index, 1)] = b;
        return this;
    }

    public final ByteBuffer put(byte[] src) {
        return put(src, 0, src.length);
    }

    public ByteBuffer put(byte[] src, int srcOffset, int byteCount) {
        if (srcOffset < 0 || byteCount < 0 || srcOffset > src.length - byteCount) {
            throw new IndexOutOfBoundsException();
        }
        System.arraycopy(src, srcOffset, data, take(byteCount, true), byteCount);
        return this;
    }

    public ByteBuffer put(ByteBuffer src) {
        if (src == this) {
            throw new IllegalArgumentException("src == this");
        }
        int count = src.remaining();
        System.arraycopy(src.data, src.take(count, false), data, take(count, true), count);
        return this;
    }

    public short getShort() {
        return (short) read(take(2, false), 2);
    }

    public short getShort(int index) {
        return (short) read(at(index, 2), 2);
    }

    public ByteBuffer putShort(short value) {
        write(take(2, true), 2, value);
        return this;
    }

    public ByteBuffer putShort(int index, short value) {
        write(at(index, 2), 2, value);
        return this;
    }

    public char getChar() {
        return (char) read(take(2, false), 2);
    }

    public char getChar(int index) {
        return (char) read(at(index, 2), 2);
    }

    public ByteBuffer putChar(char value) {
        write(take(2, true), 2, value);
        return this;
    }

    public ByteBuffer putChar(int index, char value) {
        write(at(index, 2), 2, value);
        return this;
    }

    public int getInt() {
        return (int) read(take(4, false), 4);
    }

    public int getInt(int index) {
        return (int) read(at(index, 4), 4);
    }

    public ByteBuffer putInt(int value) {
        write(take(4, true), 4, value);
        return this;
    }

    public ByteBuffer putInt(int index, int value) {
        write(at(index, 4), 4, value);
        return this;
    }

    public long getLong() {
        return read(take(8, false), 8);
    }

    public long getLong(int index) {
        return read(at(index, 8), 8);
    }

    public ByteBuffer putLong(long value) {
        write(take(8, true), 8, value);
        return this;
    }

    public ByteBuffer putLong(int index, long value) {
        write(at(index, 8), 8, value);
        return this;
    }

    public float getFloat() {
        return Float.intBitsToFloat(getInt());
    }

    public float getFloat(int index) {
        return Float.intBitsToFloat(getInt(index));
    }

    public ByteBuffer putFloat(float value) {
        return putInt(Float.floatToRawIntBits(value));
    }

    public ByteBuffer putFloat(int index, float value) {
        return putInt(index, Float.floatToRawIntBits(value));
    }

    public double getDouble() {
        return Double.longBitsToDouble(getLong());
    }

    public double getDouble(int index) {
        return Double.longBitsToDouble(getLong(index));
    }

    public ByteBuffer putDouble(double value) {
        return putLong(Double.doubleToRawLongBits(value));
    }

    public ByteBuffer putDouble(int index, double value) {
        return putLong(index, Double.doubleToRawLongBits(value));
    }

    /** 남은 부분만 보는 새 버퍼 (같은 바이트들을 함께 쓴다). 바이트 순서는 큰 쪽 먼저로 돌아간다. */
    public ByteBuffer slice() {
        return new ByteBuffer(data, offset + position, limit - position);
    }

    /** 같은 바이트들을 함께 쓰고 자리만 따로 세는 새 버퍼. */
    public ByteBuffer duplicate() {
        ByteBuffer copy = new ByteBuffer(data, offset, capacity);
        copy.position = position;
        copy.limit = limit;
        copy.mark = mark;
        return copy;
    }

    /** 읽지 않은 것을 앞으로 당기고, 그 뒤부터 쓸 수 있게 한다. */
    public ByteBuffer compact() {
        int count = remaining();
        System.arraycopy(data, offset + position, data, offset, count);
        position = count;
        limit = capacity;
        mark = -1;
        return this;
    }

    @Override
    public int compareTo(ByteBuffer other) {
        int count = Math.min(remaining(), other.remaining());
        for (int i = 0; i < count; i++) {
            byte a = data[offset + position + i];
            byte b = other.data[other.offset + other.position + i];
            if (a != b) {
                return a < b ? -1 : 1;
            }
        }
        return remaining() - other.remaining();
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof ByteBuffer && remaining() == ((ByteBuffer) other).remaining()
                && compareTo((ByteBuffer) other) == 0;
    }

    @Override
    public int hashCode() {
        int hash = 0;
        for (int i = position; i < limit; i++) {
            hash = hash + data[offset + i];
        }
        return hash;
    }

    @Override
    public String toString() {
        return "java.nio.ByteBuffer[position=" + position + ",limit=" + limit + ",capacity="
                + capacity + "]";
    }
}
