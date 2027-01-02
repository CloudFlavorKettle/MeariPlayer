/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.util;

/** 번호(int)로 큰 정수(long) 값을 찾는 표. 번호 순서로 늘어놓고 반씩 나눠 찾는다. */
public class SparseLongArray implements Cloneable {
    private int[] keys;
    private long[] values;
    private int size;

    public SparseLongArray() {
        this(10);
    }

    public SparseLongArray(int initialCapacity) {
        int capacity = Math.max(initialCapacity, 1);
        keys = new int[capacity];
        values = new long[capacity];
    }

    private int find(int key) {
        int low = 0;
        int high = size - 1;
        while (low <= high) {
            int middle = (low + high) >>> 1;
            if (keys[middle] < key) {
                low = middle + 1;
            } else if (keys[middle] > key) {
                high = middle - 1;
            } else {
                return middle;
            }
        }
        return ~low;
    }

    public long get(int key) {
        return get(key, 0);
    }

    public long get(int key, long valueIfKeyNotFound) {
        int index = find(key);
        return index < 0 ? valueIfKeyNotFound : values[index];
    }

    public void delete(int key) {
        int index = find(key);
        if (index >= 0) {
            System.arraycopy(keys, index + 1, keys, index, size - index - 1);
            System.arraycopy(values, index + 1, values, index, size - index - 1);
            size--;
        }
    }

    public void put(int key, long value) {
        int index = find(key);
        if (index >= 0) {
            values[index] = value;
            return;
        }
        index = ~index;
        if (size == keys.length) {
            int[] moreKeys = new int[size * 2];
            long[] moreValues = new long[size * 2];
            System.arraycopy(keys, 0, moreKeys, 0, size);
            System.arraycopy(values, 0, moreValues, 0, size);
            keys = moreKeys;
            values = moreValues;
        }
        System.arraycopy(keys, index, keys, index + 1, size - index);
        System.arraycopy(values, index, values, index + 1, size - index);
        keys[index] = key;
        values[index] = value;
        size++;
    }

    public void append(int key, long value) {
        put(key, value);
    }

    public int size() {
        return size;
    }

    public int keyAt(int index) {
        return keys[index];
    }

    public long valueAt(int index) {
        return values[index];
    }

    public int indexOfKey(int key) {
        return find(key);
    }

    public int indexOfValue(long value) {
        for (int i = 0; i < size; i++) {
            if (values[i] == value) {
                return i;
            }
        }
        return -1;
    }

    public void clear() {
        for (int i = 0; i < size; i++) {
            values[i] = 0;
        }
        size = 0;
    }

    @Override
    public String toString() {
        StringBuilder text = new StringBuilder("{");
        for (int i = 0; i < size; i++) {
            if (i > 0) {
                text.append(", ");
            }
            text.append(keys[i]).append('=').append(values[i]);
        }
        return text.append('}').toString();
    }
}
