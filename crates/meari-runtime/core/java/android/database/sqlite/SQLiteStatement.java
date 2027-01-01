/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database.sqlite;

import android.database.Cursor;

/** 준비해 두고 값을 바꿔 가며 여러 번 돌리는 명령. */
public final class SQLiteStatement extends SQLiteProgram {
    SQLiteStatement(SQLiteDatabase database, String sql) {
        super(database, sql);
    }

    public void execute() {
        database.run(sql, bindings());
    }

    public int executeUpdateDelete() {
        return database.run(sql, bindings());
    }

    public long executeInsert() {
        return database.run(sql, bindings()) > 0 ? database.lastInsert() : -1;
    }

    public long simpleQueryForLong() {
        Cursor found = database.find(sql, bindings());
        if (!found.moveToFirst()) {
            throw new SQLiteDoneException();
        }
        return found.getLong(0);
    }

    public String simpleQueryForString() {
        Cursor found = database.find(sql, bindings());
        if (!found.moveToFirst()) {
            throw new SQLiteDoneException();
        }
        return found.getString(0);
    }

    @Override
    public String toString() {
        return "SQLiteProgram: " + sql;
    }
}
