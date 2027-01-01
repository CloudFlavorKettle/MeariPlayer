/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database;

import android.database.sqlite.SQLiteDatabase;
import android.database.sqlite.SQLiteDoneException;

/** 데이터베이스를 다룰 때 자주 쓰는 작은 도구들. */
public class DatabaseUtils {
    public static void appendEscapedSQLString(StringBuilder sb, String sqlString) {
        sb.append('\'');
        if (sqlString.indexOf('\'') != -1) {
            int length = sqlString.length();
            for (int i = 0; i < length; i++) {
                char c = sqlString.charAt(i);
                if (c == '\'') {
                    sb.append('\'');
                }
                sb.append(c);
            }
        } else {
            sb.append(sqlString);
        }
        sb.append('\'');
    }

    public static String sqlEscapeString(String value) {
        StringBuilder escaper = new StringBuilder();
        appendEscapedSQLString(escaper, value);
        return escaper.toString();
    }

    public static String concatenateWhere(String a, String b) {
        if (a == null || a.length() == 0) {
            return b;
        }
        if (b == null || b.length() == 0) {
            return a;
        }
        return "(" + a + ") AND (" + b + ")";
    }

    public static long queryNumEntries(SQLiteDatabase db, String table) {
        return queryNumEntries(db, table, null, null);
    }

    public static long queryNumEntries(SQLiteDatabase db, String table, String selection) {
        return queryNumEntries(db, table, selection, null);
    }

    public static long queryNumEntries(SQLiteDatabase db, String table, String selection,
            String[] selectionArgs) {
        String s = selection != null && selection.length() > 0 ? " where " + selection : "";
        return longForQuery(db, "select count(*) from " + table + s, selectionArgs);
    }

    public static long longForQuery(SQLiteDatabase db, String query, String[] selectionArgs) {
        Cursor found = db.rawQuery(query, selectionArgs);
        if (!found.moveToFirst()) {
            throw new SQLiteDoneException();
        }
        return found.getLong(0);
    }

    public static String stringForQuery(SQLiteDatabase db, String query,
            String[] selectionArgs) {
        Cursor found = db.rawQuery(query, selectionArgs);
        if (!found.moveToFirst()) {
            throw new SQLiteDoneException();
        }
        return found.getString(0);
    }
}
