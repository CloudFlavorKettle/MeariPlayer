/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.util;

/** 번호(int)로 값을 찾는 표. 번호 순서로 늘어놓고 반씩 나눠 찾는다. */
public class SparseBooleanArray implements Cloneable {
    private int[] keys;
    private boolean[] values;
    private int size;

    public SparseBooleanArray() {
        this(10);
    }

    public SparseBooleanArray(int initialCapacity) {
        int capacity = Math.max(initialCapacity, 1);
        keys = new int[capacity];
        values = new boolean[capacity];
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

    public boolean get(int key) {
        return get(key, false);
    }

    public boolean get(int key, boolean valueIfKeyNotFound) {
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

    public void put(int key, boolean value) {
        int index = find(key);
        if (index >= 0) {
            values[index] = value;
            return;
        }
        index = ~index;
        if (size == keys.length) {
            int[] moreKeys = new int[size * 2];
            boolean[] moreValues = new boolean[size * 2];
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

    public void append(int key, boolean value) {
        put(key, value);
    }

    public int size() {
        return size;
    }

    public int keyAt(int index) {
        return keys[index];
    }

    public boolean valueAt(int index) {
        return values[index];
    }

    public int indexOfKey(int key) {
        return find(key);
    }

    public int indexOfValue(boolean value) {
        for (int i = 0; i < size; i++) {
            if (values[i] == value) {
                return i;
            }
        }
        return -1;
    }

    public void clear() {
        for (int i = 0; i < size; i++) {
            values[i] = false;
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
