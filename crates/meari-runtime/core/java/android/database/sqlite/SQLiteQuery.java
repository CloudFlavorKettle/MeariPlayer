/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database.sqlite;

import android.database.Cursor;

/**
 * 찾는 명령 하나와 거기에 끼울 값들. 앱의 부품(Room 등)이 커서 공장에서 이것에 값을 종류대로
 * (수는 수로) 끼운 뒤 커서를 만든다.
 */
public final class SQLiteQuery extends SQLiteProgram {
    SQLiteQuery(SQLiteDatabase database, String sql) {
        super(database, sql);
    }

    /** 지금까지 끼운 값으로 찾는다. */
    Cursor run() {
        return database.find(sql, bindings());
    }

    @Override
    public String toString() {
        return "SQLiteQuery: " + sql;
    }
}
