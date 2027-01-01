/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database.sqlite;

import java.util.ArrayList;

/** 준비해 둔 명령과 거기 끼울 값들. */
public abstract class SQLiteProgram extends SQLiteClosable {
    final SQLiteDatabase database;
    final String sql;
    private final ArrayList<Object> bindings = new ArrayList<Object>();

    SQLiteProgram(SQLiteDatabase database, String sql) {
        this.database = database;
        this.sql = sql;
    }

    private void bind(int index, Object value) {
        if (index < 1) {
            throw new IllegalArgumentException("Cannot bind argument at index " + index
                    + " because the index is out of range.");
        }
        while (bindings.size() < index) {
            bindings.add(null);
        }
        bindings.set(index - 1, value);
    }

    Object[] bindings() {
        return bindings.toArray();
    }

    public void bindNull(int index) {
        bind(index, null);
    }

    public void bindLong(int index, long value) {
        bind(index, Long.valueOf(value));
    }

    public void bindDouble(int index, double value) {
        bind(index, Double.valueOf(value));
    }

    public void bindString(int index, String value) {
        if (value == null) {
            throw new IllegalArgumentException("the bind value at index " + index + " is null");
        }
        bind(index, value);
    }

    public void bindBlob(int index, byte[] value) {
        if (value == null) {
            throw new IllegalArgumentException("the bind value at index " + index + " is null");
        }
        bind(index, value);
    }

    public void bindAllArgsAsStrings(String[] bindArgs) {
        if (bindArgs != null) {
            for (int i = bindArgs.length; i != 0; i--) {
                bindString(i, bindArgs[i - 1]);
            }
        }
    }

    public void clearBindings() {
        bindings.clear();
    }

    protected void onAllReferencesReleased() {
        clearBindings();
    }
}
