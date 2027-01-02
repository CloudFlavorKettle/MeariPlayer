/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database.sqlite;

import android.database.AbstractCursor;
import android.database.Cursor;

/**
 * 데이터베이스에서 찾은 줄들. 처음 읽을 때 찾는다 (그때까지 끼운 값으로). 메아리의 다른 커서처럼
 * 찾은 줄을 한꺼번에 가져와 들고 있는다.
 */
public class SQLiteCursor extends AbstractCursor {
    private final SQLiteQuery query;
    private final SQLiteDatabase database;
    private Cursor rows;

    public SQLiteCursor(SQLiteCursorDriver driver, String editTable, SQLiteQuery query) {
        if (query == null) {
            throw new IllegalArgumentException("query object cannot be null");
        }
        this.query = query;
        this.database = query.database;
    }

    public SQLiteCursor(SQLiteDatabase db, SQLiteCursorDriver driver, String editTable,
            SQLiteQuery query) {
        this(driver, editTable, query);
    }

    private Cursor rows() {
        if (rows == null) {
            rows = query.run();
        }
        rows.moveToPosition(getPosition());
        return rows;
    }

    public SQLiteDatabase getDatabase() {
        return database;
    }

    public void setSelectionArguments(String[] selectionArgs) {
    }

    @Override
    public int getCount() {
        if (rows == null) {
            rows = query.run();
        }
        return rows.getCount();
    }

    @Override
    public String[] getColumnNames() {
        if (rows == null) {
            rows = query.run();
        }
        return rows.getColumnNames();
    }

    @Override
    public String getString(int column) {
        return rows().getString(column);
    }

    @Override
    public short getShort(int column) {
        return rows().getShort(column);
    }

    @Override
    public int getInt(int column) {
        return rows().getInt(column);
    }

    @Override
    public long getLong(int column) {
        return rows().getLong(column);
    }

    @Override
    public float getFloat(int column) {
        return rows().getFloat(column);
    }

    @Override
    public double getDouble(int column) {
        return rows().getDouble(column);
    }

    @Override
    public boolean isNull(int column) {
        return rows().isNull(column);
    }

    @Override
    public int getType(int column) {
        return rows().getType(column);
    }

    @Override
    public byte[] getBlob(int column) {
        return rows().getBlob(column);
    }

    @Override
    public void close() {
        super.close();
        if (rows != null) {
            rows.close();
        }
    }
}
