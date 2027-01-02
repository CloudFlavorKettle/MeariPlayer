/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.util;

/** 번호(int)로 값을 찾는 표. 번호 순서로 늘어놓고 반씩 나눠 찾는다. */
public class SparseArray<E> implements Cloneable {
    private int[] keys;
    private Object[] values;
    private int size;

    public SparseArray() {
        this(10);
    }

    public SparseArray(int initialCapacity) {
        int capacity = Math.max(initialCapacity, 1);
        keys = new int[capacity];
        values = new Object[capacity];
    }

    /** 표를 베낀다 (담긴 값들은 같은 객체다). */
    @Override
    public SparseArray<E> clone() {
        SparseArray<E> copy = new SparseArray<E>(keys.length);
        System.arraycopy(keys, 0, copy.keys, 0, size);
        System.arraycopy(values, 0, copy.values, 0, size);
        copy.size = size;
        return copy;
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

    public E get(int key) {
        return get(key, null);
    }

    @SuppressWarnings("unchecked")
    public E get(int key, E valueIfKeyNotFound) {
        int index = find(key);
        return index < 0 ? valueIfKeyNotFound : (E) values[index];
    }

    public void delete(int key) {
        int index = find(key);
        if (index >= 0) {
            System.arraycopy(keys, index + 1, keys, index, size - index - 1);
            System.arraycopy(values, index + 1, values, index, size - index - 1);
            size--;
        }
    }

    public void remove(int key) {
        delete(key);
    }

    public void removeAt(int index) {
        System.arraycopy(keys, index + 1, keys, index, size - index - 1);
        System.arraycopy(values, index + 1, values, index, size - index - 1);
        size--;
        values[size] = null;
    }

    public void setValueAt(int index, E value) {
        values[index] = value;
    }

    public void put(int key, E value) {
        int index = find(key);
        if (index >= 0) {
            values[index] = value;
            return;
        }
        index = ~index;
        if (size == keys.length) {
            int[] moreKeys = new int[size * 2];
            Object[] moreValues = new Object[size * 2];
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

    public void append(int key, E value) {
        put(key, value);
    }

    public int size() {
        return size;
    }

    public int keyAt(int index) {
        return keys[index];
    }

    @SuppressWarnings("unchecked")
    public E valueAt(int index) {
        return (E) values[index];
    }

    public int indexOfKey(int key) {
        return find(key);
    }

    public int indexOfValue(E value) {
        for (int i = 0; i < size; i++) {
            if (values[i] == value) {
                return i;
            }
        }
        return -1;
    }

    public void clear() {
        for (int i = 0; i < size; i++) {
            values[i] = null;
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
