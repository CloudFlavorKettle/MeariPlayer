/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

import java.util.HashMap;
import java.util.Map;
import java.util.Set;

/** 칸 이름과 값의 묶음. 데이터베이스에 줄을 넣거나 고칠 때 쓴다. */
public final class ContentValues {
    private final HashMap<String, Object> values;

    public ContentValues() {
        values = new HashMap<String, Object>();
    }

    public ContentValues(int size) {
        values = new HashMap<String, Object>(Math.max(size, 1));
    }

    public ContentValues(ContentValues from) {
        values = new HashMap<String, Object>(from.values);
    }

    public void put(String key, String value) {
        values.put(key, value);
    }

    public void put(String key, Byte value) {
        values.put(key, value);
    }

    public void put(String key, Short value) {
        values.put(key, value);
    }

    public void put(String key, Integer value) {
        values.put(key, value);
    }

    public void put(String key, Long value) {
        values.put(key, value);
    }

    public void put(String key, Float value) {
        values.put(key, value);
    }

    public void put(String key, Double value) {
        values.put(key, value);
    }

    public void put(String key, Boolean value) {
        values.put(key, value);
    }

    public void put(String key, byte[] value) {
        values.put(key, value);
    }

    public void putNull(String key) {
        values.put(key, null);
    }

    public void putAll(ContentValues other) {
        values.putAll(other.values);
    }

    public int size() {
        return values.size();
    }

    public void remove(String key) {
        values.remove(key);
    }

    public void clear() {
        values.clear();
    }

    public boolean containsKey(String key) {
        return values.containsKey(key);
    }

    public Object get(String key) {
        return values.get(key);
    }

    public String getAsString(String key) {
        Object value = values.get(key);
        return value != null ? value.toString() : null;
    }

    public Long getAsLong(String key) {
        Object value = values.get(key);
        if (value instanceof Number) {
            return Long.valueOf(((Number) value).longValue());
        }
        if (value instanceof CharSequence) {
            try {
                return Long.valueOf(value.toString());
            } catch (NumberFormatException e) {
                return null;
            }
        }
        return null;
    }

    public Integer getAsInteger(String key) {
        Long value = getAsLong(key);
        return value == null ? null : Integer.valueOf(value.intValue());
    }

    public Short getAsShort(String key) {
        Long value = getAsLong(key);
        return value == null ? null : Short.valueOf(value.shortValue());
    }

    public Byte getAsByte(String key) {
        Long value = getAsLong(key);
        return value == null ? null : Byte.valueOf(value.byteValue());
    }

    public Double getAsDouble(String key) {
        Object value = values.get(key);
        if (value instanceof Number) {
            return Double.valueOf(((Number) value).doubleValue());
        }
        if (value instanceof CharSequence) {
            try {
                return Double.valueOf(value.toString());
            } catch (NumberFormatException e) {
                return null;
            }
        }
        return null;
    }

    public Float getAsFloat(String key) {
        Double value = getAsDouble(key);
        return value == null ? null : Float.valueOf(value.floatValue());
    }

    public Boolean getAsBoolean(String key) {
        Object value = values.get(key);
        if (value instanceof Boolean) {
            return (Boolean) value;
        }
        if (value instanceof CharSequence) {
            return Boolean.valueOf(value.toString());
        }
        if (value instanceof Number) {
            return Boolean.valueOf(((Number) value).intValue() != 0);
        }
        return null;
    }

    public byte[] getAsByteArray(String key) {
        Object value = values.get(key);
        return value instanceof byte[] ? (byte[]) value : null;
    }

    public Set<Map.Entry<String, Object>> valueSet() {
        return values.entrySet();
    }

    public Set<String> keySet() {
        return values.keySet();
    }

    @Override
    public boolean equals(Object object) {
        return object instanceof ContentValues && values.equals(((ContentValues) object).values);
    }

    @Override
    public int hashCode() {
        return values.hashCode();
    }

    @Override
    public String toString() {
        StringBuilder out = new StringBuilder();
        for (String name : values.keySet()) {
            if (out.length() > 0) {
                out.append(" ");
            }
            out.append(name).append("=").append(getAsString(name));
        }
        return out.toString();
    }
}
