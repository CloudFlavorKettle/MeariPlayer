/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

import dev.meari.android.Host;
import java.io.Serializable;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;

/**
 * 값을 차례로 적고 같은 차례로 읽는 꾸러미. 폰에서는 바이트들이지만 메아리에서는 값의 목록이다:
 * 앱이 적은 차례대로 읽는 데에는 차이가 없고, 바이트로 꺼내고 넣는 것(marshall·unmarshall)과
 * 자리를 바이트 수로 세는 것은 되지 않는다 (자리는 값의 번호다).
 */
public final class Parcel {
    private final ArrayList<Object> values = new ArrayList<Object>();
    private int position;

    private Parcel() {
    }

    public static Parcel obtain() {
        return new Parcel();
    }

    public void recycle() {
        values.clear();
        position = 0;
    }

    public int dataSize() {
        return values.size();
    }

    public int dataAvail() {
        return values.size() - position;
    }

    public int dataPosition() {
        return position;
    }

    public void setDataPosition(int pos) {
        position = pos;
    }

    public void setDataSize(int size) {
        while (values.size() > size) {
            values.remove(values.size() - 1);
        }
    }

    public byte[] marshall() {
        throw new UnsupportedOperationException("메아리의 Parcel은 바이트로 꺼낼 수 없습니다");
    }

    public void unmarshall(byte[] data, int offset, int length) {
        throw new UnsupportedOperationException("메아리의 Parcel은 바이트에서 읽을 수 없습니다");
    }

    private void write(Object value) {
        if (position < values.size()) {
            values.set(position, value);
        } else {
            values.add(value);
        }
        position++;
    }

    private Object read() {
        if (position >= values.size()) {
            throw new IllegalStateException("Parcel: 더 읽을 것이 없습니다");
        }
        return values.get(position++);
    }

    public void writeInt(int value) {
        write(Integer.valueOf(value));
    }

    public void writeLong(long value) {
        write(Long.valueOf(value));
    }

    public void writeFloat(float value) {
        write(Float.valueOf(value));
    }

    public void writeDouble(double value) {
        write(Double.valueOf(value));
    }

    public void writeByte(byte value) {
        write(Byte.valueOf(value));
    }

    public void writeBoolean(boolean value) {
        write(Integer.valueOf(value ? 1 : 0));
    }

    public void writeString(String value) {
        write(value);
    }

    public void writeCharSequence(CharSequence value) {
        write(value);
    }

    public void writeStrongBinder(IBinder value) {
        write(value);
    }

    public int readInt() {
        return ((Number) read()).intValue();
    }

    public long readLong() {
        return ((Number) read()).longValue();
    }

    public float readFloat() {
        return ((Number) read()).floatValue();
    }

    public double readDouble() {
        return ((Number) read()).doubleValue();
    }

    public byte readByte() {
        return ((Number) read()).byteValue();
    }

    public boolean readBoolean() {
        return ((Number) read()).intValue() != 0;
    }

    public String readString() {
        return (String) read();
    }

    public IBinder readStrongBinder() {
        return (IBinder) read();
    }

    // 배열과 목록은 베껴서 적는다: 적은 뒤에 앱이 고쳐도 적힌 것은 그대로다.

    public void writeByteArray(byte[] value) {
        write(value == null ? null : value.clone());
    }

    public void writeByteArray(byte[] value, int offset, int length) {
        byte[] part = new byte[length];
        System.arraycopy(value, offset, part, 0, length);
        write(part);
    }

    public void writeIntArray(int[] value) {
        write(value == null ? null : value.clone());
    }

    public void writeLongArray(long[] value) {
        write(value == null ? null : value.clone());
    }

    public void writeFloatArray(float[] value) {
        write(value == null ? null : value.clone());
    }

    public void writeDoubleArray(double[] value) {
        write(value == null ? null : value.clone());
    }

    public void writeBooleanArray(boolean[] value) {
        write(value == null ? null : value.clone());
    }

    public void writeCharArray(char[] value) {
        write(value == null ? null : value.clone());
    }

    public void writeStringArray(String[] value) {
        write(value == null ? null : value.clone());
    }

    public byte[] createByteArray() {
        return (byte[]) read();
    }

    public int[] createIntArray() {
        return (int[]) read();
    }

    public long[] createLongArray() {
        return (long[]) read();
    }

    public float[] createFloatArray() {
        return (float[]) read();
    }

    public double[] createDoubleArray() {
        return (double[]) read();
    }

    public boolean[] createBooleanArray() {
        return (boolean[]) read();
    }

    public char[] createCharArray() {
        return (char[]) read();
    }

    public String[] createStringArray() {
        return (String[]) read();
    }

    public void readByteArray(byte[] into) {
        byte[] from = (byte[]) read();
        System.arraycopy(from, 0, into, 0, from.length);
    }

    public void readIntArray(int[] into) {
        int[] from = (int[]) read();
        System.arraycopy(from, 0, into, 0, from.length);
    }

    public void readStringArray(String[] into) {
        String[] from = (String[]) read();
        System.arraycopy(from, 0, into, 0, from.length);
    }

    public void writeStringList(List<String> value) {
        write(value == null ? null : new ArrayList<String>(value));
    }

    @SuppressWarnings("unchecked")
    public ArrayList<String> createStringArrayList() {
        return (ArrayList<String>) read();
    }

    @SuppressWarnings("unchecked")
    public void readStringList(List<String> into) {
        List<String> from = (List<String>) read();
        into.clear();
        into.addAll(from);
    }

    public void writeBundle(Bundle value) {
        write(value == null ? null : new Bundle(value));
    }

    public Bundle readBundle() {
        return (Bundle) read();
    }

    public Bundle readBundle(ClassLoader loader) {
        return (Bundle) read();
    }

    public void writeSerializable(Serializable value) {
        write(value);
    }

    public Serializable readSerializable() {
        return (Serializable) read();
    }

    /**
     * 꾸러미에 적을 수 있는 객체. 폰에서는 그 객체의 writeToParcel이 자기 속을 적지만 메아리에서는
     * 객체를 그대로 쥔다 (writeToParcel을 부르지 않는다). 읽으면 같은 객체가 나온다.
     */
    public void writeParcelable(Parcelable value, int flags) {
        write(value);
    }

    @SuppressWarnings("unchecked")
    public <T extends Parcelable> T readParcelable(ClassLoader loader) {
        return (T) read();
    }

    @SuppressWarnings("unchecked")
    public <T> T readParcelable(ClassLoader loader, Class<T> type) {
        return (T) read();
    }

    public <T extends Parcelable> void writeParcelableArray(T[] value, int flags) {
        write(value == null ? null : value.clone());
    }

    public Parcelable[] readParcelableArray(ClassLoader loader) {
        return (Parcelable[]) read();
    }

    public <T extends Parcelable> void writeTypedObject(T value, int flags) {
        write(value);
    }

    @SuppressWarnings("unchecked")
    public <T> T readTypedObject(Parcelable.Creator<T> creator) {
        return (T) read();
    }

    public <T extends Parcelable> void writeTypedList(List<T> value) {
        write(value == null ? null : new ArrayList<T>(value));
    }

    @SuppressWarnings("unchecked")
    public <T> ArrayList<T> createTypedArrayList(Parcelable.Creator<T> creator) {
        return (ArrayList<T>) read();
    }

    @SuppressWarnings("unchecked")
    public <T> void readTypedList(List<T> into, Parcelable.Creator<T> creator) {
        List<T> from = (List<T>) read();
        into.clear();
        if (from != null) {
            into.addAll(from);
        }
    }

    public <T extends Parcelable> void writeTypedArray(T[] value, int flags) {
        write(value == null ? null : value.clone());
    }

    @SuppressWarnings("unchecked")
    public <T> T[] createTypedArray(Parcelable.Creator<T> creator) {
        return (T[]) read();
    }

    public void writeList(List value) {
        write(value == null ? null : new ArrayList<Object>(value));
    }

    @SuppressWarnings("unchecked")
    public void readList(List into, ClassLoader loader) {
        List<Object> from = (List<Object>) read();
        if (from != null) {
            into.addAll(from);
        }
    }

    public ArrayList readArrayList(ClassLoader loader) {
        return (ArrayList) read();
    }

    public void writeMap(Map value) {
        write(value == null ? null : new java.util.HashMap<Object, Object>(value));
    }

    @SuppressWarnings("unchecked")
    public void readMap(Map into, ClassLoader loader) {
        Map<Object, Object> from = (Map<Object, Object>) read();
        if (from != null) {
            into.putAll(from);
        }
    }

    public java.util.HashMap readHashMap(ClassLoader loader) {
        return (java.util.HashMap) read();
    }

    public void writeValue(Object value) {
        write(value);
    }

    public Object readValue(ClassLoader loader) {
        return read();
    }

    public void writeArray(Object[] value) {
        write(value == null ? null : value.clone());
    }

    public Object[] readArray(ClassLoader loader) {
        return (Object[]) read();
    }

    public void writeNoException() {
    }

    public void readException() {
    }

    public void writeInterfaceToken(String name) {
        Host.notice("Parcel.writeInterfaceToken (다른 프로그램과 주고받는 일은 없다)");
    }

    public void enforceInterface(String name) {
    }
}
