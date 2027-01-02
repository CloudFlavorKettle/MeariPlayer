/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

import java.io.Serializable;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.Set;

/** 이름으로 값을 넣고 꺼내는 꾸러미. */
public final class Bundle implements Parcelable {
    private final HashMap<String, Object> map = new HashMap<String, Object>();

    public Bundle() {
    }

    public Bundle(Bundle other) {
        map.putAll(other.map);
    }

    public void putAll(Bundle other) {
        map.putAll(other.map);
    }

    public int size() {
        return map.size();
    }

    public boolean isEmpty() {
        return map.isEmpty();
    }

    public void clear() {
        map.clear();
    }

    public boolean containsKey(String key) {
        return map.containsKey(key);
    }

    public Object get(String key) {
        return map.get(key);
    }

    public void remove(String key) {
        map.remove(key);
    }

    public Set<String> keySet() {
        return map.keySet();
    }

    public void putStringArray(String key, String[] value) {
        map.put(key, value);
    }

    public String[] getStringArray(String key) {
        Object value = map.get(key);
        return value instanceof String[] ? (String[]) value : null;
    }

    public void putIntArray(String key, int[] value) {
        map.put(key, value);
    }

    public int[] getIntArray(String key) {
        Object value = map.get(key);
        return value instanceof int[] ? (int[]) value : null;
    }

    public void putString(String key, String value) {
        map.put(key, value);
    }

    public void putInt(String key, int value) {
        map.put(key, value);
    }

    public void putLong(String key, long value) {
        map.put(key, value);
    }

    public void putBoolean(String key, boolean value) {
        map.put(key, value);
    }

    public void putFloat(String key, float value) {
        map.put(key, value);
    }

    public void putDouble(String key, double value) {
        map.put(key, value);
    }

    public String getString(String key) {
        Object value = map.get(key);
        return value instanceof String ? (String) value : null;
    }

    public String getString(String key, String defaultValue) {
        String value = getString(key);
        return value != null ? value : defaultValue;
    }

    public int getInt(String key) {
        return getInt(key, 0);
    }

    public int getInt(String key, int defaultValue) {
        Object value = map.get(key);
        return value instanceof Integer ? (Integer) value : defaultValue;
    }

    public long getLong(String key) {
        return getLong(key, 0L);
    }

    public long getLong(String key, long defaultValue) {
        Object value = map.get(key);
        return value instanceof Long ? (Long) value : defaultValue;
    }

    public boolean getBoolean(String key) {
        return getBoolean(key, false);
    }

    public boolean getBoolean(String key, boolean defaultValue) {
        Object value = map.get(key);
        return value instanceof Boolean ? (Boolean) value : defaultValue;
    }

    public float getFloat(String key) {
        return getFloat(key, 0.0f);
    }

    public float getFloat(String key, float defaultValue) {
        Object value = map.get(key);
        return value instanceof Float ? (Float) value : defaultValue;
    }

    public double getDouble(String key) {
        return getDouble(key, 0.0);
    }

    public double getDouble(String key, double defaultValue) {
        Object value = map.get(key);
        return value instanceof Double ? (Double) value : defaultValue;
    }

    // 아래 것들은 폰에서는 적어서 보내지만 메아리에서는 객체를 그대로 쥔다.

    public void putParcelable(String key, Parcelable value) {
        map.put(key, value);
    }

    @SuppressWarnings("unchecked")
    public <T extends Parcelable> T getParcelable(String key) {
        Object value = map.get(key);
        return value instanceof Parcelable ? (T) value : null;
    }

    @SuppressWarnings("unchecked")
    public <T> T getParcelable(String key, Class<T> type) {
        Object value = map.get(key);
        return type.isInstance(value) ? (T) value : null;
    }

    public void putParcelableArray(String key, Parcelable[] value) {
        map.put(key, value);
    }

    public Parcelable[] getParcelableArray(String key) {
        Object value = map.get(key);
        return value instanceof Parcelable[] ? (Parcelable[]) value : null;
    }

    public void putParcelableArrayList(String key, ArrayList<? extends Parcelable> value) {
        map.put(key, value);
    }

    @SuppressWarnings("unchecked")
    public <T extends Parcelable> ArrayList<T> getParcelableArrayList(String key) {
        Object value = map.get(key);
        return value instanceof ArrayList ? (ArrayList<T>) value : null;
    }

    public void putSerializable(String key, Serializable value) {
        map.put(key, value);
    }

    public Serializable getSerializable(String key) {
        Object value = map.get(key);
        return value instanceof Serializable ? (Serializable) value : null;
    }

    public void putBundle(String key, Bundle value) {
        map.put(key, value);
    }

    public Bundle getBundle(String key) {
        Object value = map.get(key);
        return value instanceof Bundle ? (Bundle) value : null;
    }

    public void putCharSequence(String key, CharSequence value) {
        map.put(key, value);
    }

    public CharSequence getCharSequence(String key) {
        Object value = map.get(key);
        return value instanceof CharSequence ? (CharSequence) value : null;
    }

    public CharSequence getCharSequence(String key, CharSequence defaultValue) {
        CharSequence value = getCharSequence(key);
        return value == null ? defaultValue : value;
    }

    public void putStringArrayList(String key, ArrayList<String> value) {
        map.put(key, value);
    }

    @SuppressWarnings("unchecked")
    public ArrayList<String> getStringArrayList(String key) {
        Object value = map.get(key);
        return value instanceof ArrayList ? (ArrayList<String>) value : null;
    }

    public void putIntegerArrayList(String key, ArrayList<Integer> value) {
        map.put(key, value);
    }

    @SuppressWarnings("unchecked")
    public ArrayList<Integer> getIntegerArrayList(String key) {
        Object value = map.get(key);
        return value instanceof ArrayList ? (ArrayList<Integer>) value : null;
    }

    public void putByteArray(String key, byte[] value) {
        map.put(key, value);
    }

    public byte[] getByteArray(String key) {
        Object value = map.get(key);
        return value instanceof byte[] ? (byte[]) value : null;
    }

    public void putLongArray(String key, long[] value) {
        map.put(key, value);
    }

    public long[] getLongArray(String key) {
        Object value = map.get(key);
        return value instanceof long[] ? (long[]) value : null;
    }

    public void putFloatArray(String key, float[] value) {
        map.put(key, value);
    }

    public float[] getFloatArray(String key) {
        Object value = map.get(key);
        return value instanceof float[] ? (float[]) value : null;
    }

    public void putBooleanArray(String key, boolean[] value) {
        map.put(key, value);
    }

    public boolean[] getBooleanArray(String key) {
        Object value = map.get(key);
        return value instanceof boolean[] ? (boolean[]) value : null;
    }

    public int describeContents() {
        return 0;
    }

    public void writeToParcel(Parcel dest, int flags) {
        dest.writeBundle(this);
    }
}
