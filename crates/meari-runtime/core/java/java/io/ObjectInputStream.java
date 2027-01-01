/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.io;

/**
 * ObjectOutputStream이 저장한 객체를 되살린다. 메아리만의 형식이라 폰이나 다른 자바가 쓴
 * 것은 읽지 못한다 (StreamCorruptedException). 객체의 필드를 저장된 그대로 채우며,
 * 생성자와 클래스의 readObject·readResolve는 부르지 않는다. 저장한 뒤에 클래스에서
 * 없어진 필드는 버리고, 새로 생긴 필드는 0이나 null로 둔다.
 */
public class ObjectInputStream extends InputStream implements ObjectInput {
    /** 자바의 직렬화에서 필드를 이름으로 읽는 길. 메아리에는 없다. */
    public abstract static class GetField {
        public abstract boolean defaulted(String name) throws IOException;

        public abstract boolean get(String name, boolean defaultValue) throws IOException;

        public abstract byte get(String name, byte defaultValue) throws IOException;

        public abstract char get(String name, char defaultValue) throws IOException;

        public abstract short get(String name, short defaultValue) throws IOException;

        public abstract int get(String name, int defaultValue) throws IOException;

        public abstract long get(String name, long defaultValue) throws IOException;

        public abstract float get(String name, float defaultValue) throws IOException;

        public abstract double get(String name, double defaultValue) throws IOException;

        public abstract Object get(String name, Object defaultValue) throws IOException;
    }

    private final DataInputStream in;

    public ObjectInputStream(InputStream input) throws IOException {
        if (input == null) {
            throw new NullPointerException("input == null");
        }
        this.in = new DataInputStream(input);
    }

    private static native Object decode(byte[] bytes) throws IOException;

    public final Object readObject() throws IOException, ClassNotFoundException {
        int length = in.readInt();
        if (length == -1) {
            return null;
        }
        // 터무니없는 길이는 깨진 것이다: 그만큼을 먼저 잡지 않고 읽어 가며 확인한다.
        if (length < 0) {
            throw new StreamCorruptedException("저장된 객체가 깨졌습니다");
        }
        ByteArrayOutputStream collected = new ByteArrayOutputStream();
        byte[] buffer = new byte[8192];
        int left = length;
        while (left > 0) {
            int count = in.read(buffer, 0, Math.min(left, buffer.length));
            if (count <= 0) {
                throw new EOFException();
            }
            collected.write(buffer, 0, count);
            left -= count;
        }
        return decode(collected.toByteArray());
    }

    public Object readUnshared() throws IOException, ClassNotFoundException {
        return readObject();
    }

    /** 클래스의 readObject 안에서만 쓰는 것인데, 메아리는 그 메서드를 부르지 않는다. */
    public void defaultReadObject() throws IOException, ClassNotFoundException {
        throw new NotActiveException("not in call to readObject");
    }

    public GetField readFields() throws IOException, ClassNotFoundException {
        throw new NotActiveException("not in call to readObject");
    }

    @Override
    public int read() throws IOException {
        return in.read();
    }

    @Override
    public int read(byte[] buffer, int offset, int length) throws IOException {
        return in.read(buffer, offset, length);
    }

    @Override
    public int available() throws IOException {
        return in.available();
    }

    @Override
    public long skip(long count) throws IOException {
        return in.skip(count);
    }

    public boolean readBoolean() throws IOException {
        return in.readBoolean();
    }

    public byte readByte() throws IOException {
        return in.readByte();
    }

    public char readChar() throws IOException {
        return in.readChar();
    }

    public double readDouble() throws IOException {
        return in.readDouble();
    }

    public float readFloat() throws IOException {
        return in.readFloat();
    }

    public void readFully(byte[] destination) throws IOException {
        in.readFully(destination);
    }

    public void readFully(byte[] destination, int offset, int length) throws IOException {
        in.readFully(destination, offset, length);
    }

    public int readInt() throws IOException {
        return in.readInt();
    }

    @Deprecated
    public String readLine() throws IOException {
        return in.readLine();
    }

    public long readLong() throws IOException {
        return in.readLong();
    }

    public short readShort() throws IOException {
        return in.readShort();
    }

    public int readUnsignedByte() throws IOException {
        return in.readUnsignedByte();
    }

    public int readUnsignedShort() throws IOException {
        return in.readUnsignedShort();
    }

    public String readUTF() throws IOException {
        return in.readUTF();
    }

    public int skipBytes(int count) throws IOException {
        return in.skipBytes(count);
    }

    @Override
    public void close() throws IOException {
        in.close();
    }
}
