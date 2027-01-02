/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.util;

import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.Map;

/**
 * 작은 표. 폰의 것은 배열 둘로 메모리를 아끼지만, 메아리의 것은 넣은 차례를 기억하는 보통
 * 표다: 자리 번호(keyAt 등)는 넣은 차례이고, 폰처럼 키의 해시 차례가 아니다.
 */
public class ArrayMap<K, V> extends LinkedHashMap<K, V> {
    public ArrayMap() {
    }

    public ArrayMap(int capacity) {
        super(Math.max(capacity, 1));
    }

    public ArrayMap(ArrayMap<K, V> map) {
        if (map != null) {
            putAll(map);
        }
    }

    public void ensureCapacity(int minimumCapacity) {
    }

    private Map.Entry<K, V> entryAt(int index) {
        if (index < 0 || index >= size()) {
            throw new ArrayIndexOutOfBoundsException(index);
        }
        int at = 0;
        for (Map.Entry<K, V> entry : entrySet()) {
            if (at++ == index) {
                return entry;
            }
        }
        throw new ArrayIndexOutOfBoundsException(index);
    }

    public int indexOfKey(Object key) {
        int at = 0;
        for (K have : keySet()) {
            if (key == null ? have == null : key.equals(have)) {
                return at;
            }
            at++;
        }
        return -1;
    }

    public K keyAt(int index) {
        return entryAt(index).getKey();
    }

    public V valueAt(int index) {
        return entryAt(index).getValue();
    }

    public V setValueAt(int index, V value) {
        return entryAt(index).setValue(value);
    }

    public V removeAt(int index) {
        return remove(entryAt(index).getKey());
    }

    public void putAll(ArrayMap<? extends K, ? extends V> map) {
        super.putAll(map);
    }

    public boolean containsAll(java.util.Collection<?> collection) {
        return keySet().containsAll(collection);
    }

    public boolean removeAll(java.util.Collection<?> collection) {
        return keySet().removeAll(collection);
    }

    public boolean retainAll(java.util.Collection<?> collection) {
        return keySet().retainAll(new ArrayList<Object>(collection));
    }
}
