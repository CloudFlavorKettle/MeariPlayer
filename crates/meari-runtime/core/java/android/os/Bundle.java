/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

import java.util.HashMap;
import java.util.Set;

/** 이름으로 값을 넣고 꺼내는 꾸러미. */
public final class Bundle {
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
}
