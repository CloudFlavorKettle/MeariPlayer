/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.io;

/**
 * 객체를 저장한다. 자바의 직렬화 형식이 아니라 메아리만의 형식으로 적는다: 메아리가 쓴
 * 것은 메아리만 읽을 수 있고, 폰이나 다른 자바가 쓴 것은 읽지 못한다. 객체에서 닿는
 * 것들의 필드를 그대로 적으며, 클래스의 writeObject·writeReplace는 부르지 않는다.
 * writeObject를 부를 때마다 따로 적으므로, 같은 객체를 두 번 쓰면 읽을 때 둘이 된다.
 */
public class ObjectOutputStream extends OutputStream implements ObjectOutput {
    /** 자바의 직렬화에서 필드를 이름으로 적는 길. 메아리에는 없다. */
    public abstract static class PutField {
        public abstract void put(String name, boolean value);

        public abstract void put(String name, int value);

        public abstract void put(String name, long value);

        public abstract void put(String name, float value);

        public abstract void put(String name, double value);

        public abstract void put(String name, Object value);
    }

    private final DataOutputStream out;

    public ObjectOutputStream(OutputStream output) throws IOException {
        if (output == null) {
            throw new NullPointerException("output == null");
        }
        this.out = new DataOutputStream(output);
    }

    /** 객체에서 닿는 것들을 바이트들로. 저장할 수 없는 것이 있으면 NotSerializableException. */
    private static native byte[] encode(Object object) throws IOException;

    public final void writeObject(Object object) throws IOException {
        if (object == null) {
            out.writeInt(-1);
            return;
        }
        byte[] bytes = encode(object);
        out.writeInt(bytes.length);
        out.write(bytes, 0, bytes.length);
    }

    public void writeUnshared(Object object) throws IOException {
        writeObject(object);
    }

    /** 클래스의 writeObject 안에서만 쓰는 것인데, 메아리는 그 메서드를 부르지 않는다. */
    public void defaultWriteObject() throws IOException {
        throw new NotActiveException("not in call to writeObject");
    }

    public PutField putFields() throws IOException {
        throw new NotActiveException("not in call to writeObject");
    }

    public void writeFields() throws IOException {
        throw new NotActiveException("not in call to writeObject");
    }

    public void reset() throws IOException {
    }

    public void useProtocolVersion(int version) throws IOException {
    }

    @Override
    public void write(int value) throws IOException {
        out.write(value);
    }

    @Override
    public void write(byte[] buffer) throws IOException {
        out.write(buffer, 0, buffer.length);
    }

    @Override
    public void write(byte[] buffer, int offset, int length) throws IOException {
        out.write(buffer, offset, length);
    }

    public void writeBoolean(boolean value) throws IOException {
        out.writeBoolean(value);
    }

    public void writeByte(int value) throws IOException {
        out.writeByte(value);
    }

    public void writeBytes(String value) throws IOException {
        out.writeBytes(value);
    }

    public void writeChar(int value) throws IOException {
        out.writeChar(value);
    }

    public void writeChars(String value) throws IOException {
        out.writeChars(value);
    }

    public void writeDouble(double value) throws IOException {
        out.writeDouble(value);
    }

    public void writeFloat(float value) throws IOException {
        out.writeFloat(value);
    }

    public void writeInt(int value) throws IOException {
        out.writeInt(value);
    }

    public void writeLong(long value) throws IOException {
        out.writeLong(value);
    }

    public void writeShort(int value) throws IOException {
        out.writeShort(value);
    }

    public void writeUTF(String value) throws IOException {
        out.writeUTF(value);
    }

    @Override
    public void flush() throws IOException {
        out.flush();
    }

    @Override
    public void close() throws IOException {
        out.close();
    }
}
