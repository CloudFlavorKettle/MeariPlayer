/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database.sqlite;

import android.content.ContentValues;
import android.database.Cursor;
import android.database.SQLException;
import android.util.Log;
import dev.meari.android.Host;
import dev.meari.android.RowsCursor;
import java.io.File;
import java.util.Iterator;
import java.util.Locale;
import java.util.Map;

/**
 * 데이터베이스 하나. 밑에서 일하는 것은 폰에서처럼 진짜 SQLite이고, 파일도 폰과 같은 자리
 * (앱 폴더의 databases)에 같은 형식으로 생긴다.
 */
public final class SQLiteDatabase extends SQLiteClosable {
    public static final int CONFLICT_ROLLBACK = 1;
    public static final int CONFLICT_ABORT = 2;
    public static final int CONFLICT_FAIL = 3;
    public static final int CONFLICT_IGNORE = 4;
    public static final int CONFLICT_REPLACE = 5;
    public static final int CONFLICT_NONE = 0;

    public static final int OPEN_READWRITE = 0x00000000;
    public static final int OPEN_READONLY = 0x00000001;
    public static final int NO_LOCALIZED_COLLATORS = 0x00000010;
    public static final int CREATE_IF_NECESSARY = 0x10000000;
    public static final int ENABLE_WRITE_AHEAD_LOGGING = 0x20000000;
    public static final int MAX_SQL_CACHE_SIZE = 100;
    public static final int SQLITE_MAX_LIKE_PATTERN_LENGTH = 50000;

    private static final String[] CONFLICT_WORDS =
            {"", " OR ROLLBACK ", " OR ABORT ", " OR FAIL ", " OR IGNORE ", " OR REPLACE "};

    /** 커서를 앱이 만든 것으로 바꿔 끼우는 것. 메아리는 쓰지 않는다. */
    public interface CursorFactory {
        Cursor newCursor(SQLiteDatabase db, SQLiteCursorDriver masterQuery, String editTable,
                SQLiteQuery query);
    }

    private final String path;
    private final boolean readOnly;
    private int handle;

    // 겹쳐 연 트랜잭션: 깊이, 가장 바깥 것이 성공했다고 표시됐는지, 안쪽에서 실패한 것이 있는지.
    private int depth;
    private boolean marked;
    private boolean childFailed;

    private SQLiteDatabase(String path, int flags) {
        this.path = path;
        this.readOnly = (flags & OPEN_READONLY) != 0;
        this.handle = Host.dbOpen(path, (flags & CREATE_IF_NECESSARY) != 0, readOnly);
    }

    public static SQLiteDatabase openDatabase(String path, CursorFactory factory, int flags) {
        return new SQLiteDatabase(":memory:".equals(path) ? null : path, flags);
    }

    public static SQLiteDatabase openDatabase(String path, CursorFactory factory, int flags,
            android.database.DatabaseErrorHandler errorHandler) {
        return openDatabase(path, factory, flags);
    }

    public static SQLiteDatabase openOrCreateDatabase(File file, CursorFactory factory) {
        return openOrCreateDatabase(file.getPath(), factory);
    }

    public static SQLiteDatabase openOrCreateDatabase(String path, CursorFactory factory) {
        return openDatabase(path, factory, CREATE_IF_NECESSARY);
    }

    public static SQLiteDatabase openOrCreateDatabase(String path, CursorFactory factory,
            android.database.DatabaseErrorHandler errorHandler) {
        return openDatabase(path, factory, CREATE_IF_NECESSARY);
    }

    /** 메모리 안에만 있는 데이터베이스. 닫으면 사라진다. */
    public static SQLiteDatabase create(CursorFactory factory) {
        return new SQLiteDatabase(null, CREATE_IF_NECESSARY);
    }

    public static boolean deleteDatabase(File file) {
        if (file == null) {
            throw new IllegalArgumentException("file must not be null");
        }
        boolean deleted = file.delete();
        deleted |= new File(file.getPath() + "-journal").delete();
        deleted |= new File(file.getPath() + "-shm").delete();
        deleted |= new File(file.getPath() + "-wal").delete();
        return deleted;
    }

    public static int releaseMemory() {
        return 0;
    }

    // ---- 런타임에 넘기기 ----

    /** 값들을 런타임이 알아듣는 모양으로: null, String, byte[], long[1], double[1]. */
    private static Object[] pack(Object[] args) {
        if (args == null) {
            return null;
        }
        Object[] packed = new Object[args.length];
        for (int i = 0; i < args.length; i++) {
            Object value = args[i];
            if (value == null || value instanceof String || value instanceof byte[]) {
                packed[i] = value;
            } else if (value instanceof Boolean) {
                packed[i] = new long[] {((Boolean) value).booleanValue() ? 1 : 0};
            } else if (value instanceof Double || value instanceof Float) {
                packed[i] = new double[] {((Number) value).doubleValue()};
            } else if (value instanceof Number) {
                packed[i] = new long[] {((Number) value).longValue()};
            } else {
                packed[i] = value.toString();
            }
        }
        return packed;
    }

    private int open() {
        if (handle == 0) {
            throw new IllegalStateException(
                    "attempt to re-open an already-closed object: SQLiteDatabase: " + path);
        }
        return handle;
    }

    /** 명령을 돌리고 바뀐 줄 수를 돌려준다. */
    int run(String sql, Object[] args) {
        return Host.dbExec(open(), sql, pack(args));
    }

    Cursor find(String sql, Object[] args) {
        return new RowsCursor(Host.dbQuery(open(), sql, pack(args)));
    }

    long lastInsert() {
        return Host.dbLastInsert(open());
    }

    // ---- 명령 ----

    public void execSQL(String sql) throws SQLException {
        run(sql, null);
    }

    public void execSQL(String sql, Object[] bindArgs) throws SQLException {
        if (bindArgs == null) {
            throw new IllegalArgumentException("Empty bindArgs");
        }
        run(sql, bindArgs);
    }

    public SQLiteStatement compileStatement(String sql) throws SQLException {
        open();
        return new SQLiteStatement(this, sql);
    }

    public Cursor rawQuery(String sql, String[] selectionArgs) {
        return find(sql, selectionArgs);
    }

    public Cursor rawQuery(String sql, String[] selectionArgs,
            android.os.CancellationSignal cancellationSignal) {
        return find(sql, selectionArgs);
    }

    /**
     * 커서 공장이 있으면 폰에서처럼 공장에 찾는 명령(SQLiteQuery)을 넘겨 커서를 만들게 한다: 앱의
     * 부품(Room 등)이 그 자리에서 값을 종류대로 끼운다.
     */
    public Cursor rawQueryWithFactory(CursorFactory factory, String sql, String[] selectionArgs,
            String editTable) {
        if (factory == null) {
            return find(sql, selectionArgs);
        }
        SQLiteQuery query = new SQLiteQuery(this, sql);
        for (int i = 0; selectionArgs != null && i < selectionArgs.length; i++) {
            query.bindString(i + 1, selectionArgs[i]);
        }
        SQLiteCursorDriver driver = new SQLiteCursorDriver() {
            public Cursor query(CursorFactory factory, String[] bindArgs) {
                return null;
            }

            public void cursorDeactivated() {
            }

            public void cursorRequeried(Cursor cursor) {
            }

            public void cursorClosed() {
            }

            public void setBindArguments(String[] bindArgs) {
            }
        };
        Cursor made = factory.newCursor(this, driver, editTable, query);
        return made != null ? made : query.run();
    }

    public Cursor rawQueryWithFactory(CursorFactory factory, String sql, String[] selectionArgs,
            String editTable, android.os.CancellationSignal cancellationSignal) {
        return rawQueryWithFactory(factory, sql, selectionArgs, editTable);
    }

    public Cursor query(String table, String[] columns, String selection,
            String[] selectionArgs, String groupBy, String having, String orderBy) {
        return query(false, table, columns, selection, selectionArgs, groupBy, having, orderBy,
                null);
    }

    public Cursor query(String table, String[] columns, String selection,
            String[] selectionArgs, String groupBy, String having, String orderBy,
            String limit) {
        return query(false, table, columns, selection, selectionArgs, groupBy, having, orderBy,
                limit);
    }

    public Cursor query(boolean distinct, String table, String[] columns, String selection,
            String[] selectionArgs, String groupBy, String having, String orderBy,
            String limit) {
        String sql = SQLiteQueryBuilder.buildQueryString(distinct, table, columns, selection,
                groupBy, having, orderBy, limit);
        return find(sql, selectionArgs);
    }

    public Cursor query(boolean distinct, String table, String[] columns, String selection,
            String[] selectionArgs, String groupBy, String having, String orderBy,
            String limit, android.os.CancellationSignal cancellationSignal) {
        return query(distinct, table, columns, selection, selectionArgs, groupBy, having,
                orderBy, limit);
    }

    public long insert(String table, String nullColumnHack, ContentValues values) {
        try {
            return insertWithOnConflict(table, nullColumnHack, values, CONFLICT_NONE);
        } catch (SQLException e) {
            Log.e("SQLiteDatabase", "Error inserting " + values, e);
            return -1;
        }
    }

    public long insertOrThrow(String table, String nullColumnHack, ContentValues values)
            throws SQLException {
        return insertWithOnConflict(table, nullColumnHack, values, CONFLICT_NONE);
    }

    public long replace(String table, String nullColumnHack, ContentValues initialValues) {
        try {
            return insertWithOnConflict(table, nullColumnHack, initialValues, CONFLICT_REPLACE);
        } catch (SQLException e) {
            Log.e("SQLiteDatabase", "Error inserting " + initialValues, e);
            return -1;
        }
    }

    public long replaceOrThrow(String table, String nullColumnHack,
            ContentValues initialValues) throws SQLException {
        return insertWithOnConflict(table, nullColumnHack, initialValues, CONFLICT_REPLACE);
    }

    public long insertWithOnConflict(String table, String nullColumnHack,
            ContentValues initialValues, int conflictAlgorithm) {
        StringBuilder sql = new StringBuilder();
        sql.append("INSERT");
        sql.append(CONFLICT_WORDS[conflictAlgorithm]);
        sql.append(" INTO ");
        sql.append(table);
        sql.append('(');
        int size = initialValues != null ? initialValues.size() : 0;
        Object[] args = null;
        if (size > 0) {
            args = new Object[size];
            int i = 0;
            Iterator<Map.Entry<String, Object>> each = initialValues.valueSet().iterator();
            while (each.hasNext()) {
                Map.Entry<String, Object> entry = each.next();
                sql.append(i > 0 ? "," : "");
                sql.append(entry.getKey());
                args[i++] = entry.getValue();
            }
            sql.append(") VALUES (");
            for (i = 0; i < size; i++) {
                sql.append(i > 0 ? ",?" : "?");
            }
        } else {
            sql.append(nullColumnHack).append(") VALUES (NULL");
        }
        sql.append(')');
        // 무시된(IGNORE) 넣기는 바뀐 줄이 없다.
        return run(sql.toString(), args) > 0 ? lastInsert() : -1;
    }

    public int update(String table, ContentValues values, String whereClause,
            String[] whereArgs) {
        return updateWithOnConflict(table, values, whereClause, whereArgs, CONFLICT_NONE);
    }

    public int updateWithOnConflict(String table, ContentValues values, String whereClause,
            String[] whereArgs, int conflictAlgorithm) {
        if (values == null || values.size() == 0) {
            throw new IllegalArgumentException("Empty values");
        }
        StringBuilder sql = new StringBuilder(120);
        sql.append("UPDATE ");
        sql.append(CONFLICT_WORDS[conflictAlgorithm]);
        sql.append(table);
        sql.append(" SET ");
        int setSize = values.size();
        int argsSize = whereArgs == null ? setSize : setSize + whereArgs.length;
        Object[] args = new Object[argsSize];
        int i = 0;
        Iterator<Map.Entry<String, Object>> each = values.valueSet().iterator();
        while (each.hasNext()) {
            Map.Entry<String, Object> entry = each.next();
            sql.append(i > 0 ? "," : "");
            sql.append(entry.getKey());
            args[i++] = entry.getValue();
            sql.append("=?");
        }
        if (whereArgs != null) {
            for (i = setSize; i < argsSize; i++) {
                args[i] = whereArgs[i - setSize];
            }
        }
        if (whereClause != null && whereClause.length() > 0) {
            sql.append(" WHERE ");
            sql.append(whereClause);
        }
        return run(sql.toString(), args);
    }

    public int delete(String table, String whereClause, String[] whereArgs) {
        String where = whereClause != null && whereClause.length() > 0
                ? " WHERE " + whereClause : "";
        return run("DELETE FROM " + table + where, whereArgs);
    }

    // ---- 트랜잭션 ----

    public void beginTransaction() {
        if (depth == 0) {
            run("BEGIN EXCLUSIVE", null);
            marked = false;
            childFailed = false;
        } else if (marked) {
            throw new IllegalStateException("Cannot call beginTransaction between "
                    + "calling setTransactionSuccessful and endTransaction");
        }
        depth++;
    }

    public void beginTransactionNonExclusive() {
        if (depth == 0) {
            run("BEGIN IMMEDIATE", null);
            marked = false;
            childFailed = false;
            depth++;
        } else {
            beginTransaction();
        }
    }

    public void beginTransactionWithListener(SQLiteTransactionListener listener) {
        beginTransaction();
    }

    public void setTransactionSuccessful() {
        if (depth == 0) {
            throw new IllegalStateException(
                    "Cannot perform this operation because there is no current transaction.");
        }
        if (marked) {
            throw new IllegalStateException("Cannot perform this operation because the "
                    + "transaction has already been marked successful.");
        }
        marked = true;
    }

    public void endTransaction() {
        if (depth == 0) {
            throw new IllegalStateException(
                    "Cannot perform this operation because there is no current transaction.");
        }
        boolean successful = marked && !childFailed;
        marked = false;
        depth--;
        if (depth > 0) {
            // 안쪽 것이 실패하면 바깥 것도 되돌린다.
            if (!successful) {
                childFailed = true;
            }
            return;
        }
        childFailed = false;
        run(successful ? "COMMIT" : "ROLLBACK", null);
    }

    public boolean inTransaction() {
        return depth > 0;
    }

    public boolean yieldIfContendedSafely() {
        return false;
    }

    public boolean yieldIfContendedSafely(long sleepAfterYieldDelay) {
        return false;
    }

    public boolean isDbLockedByCurrentThread() {
        return depth > 0;
    }

    // ---- 그 밖 ----

    private long pragma(String name) {
        Cursor found = find("PRAGMA " + name, null);
        return found.moveToFirst() ? found.getLong(0) : 0;
    }

    public int getVersion() {
        return (int) pragma("user_version");
    }

    public void setVersion(int version) {
        run("PRAGMA user_version = " + version, null);
    }

    public boolean needUpgrade(int newVersion) {
        return newVersion > getVersion();
    }

    public long getPageSize() {
        return pragma("page_size");
    }

    public long getMaximumSize() {
        return pragma("max_page_count") * getPageSize();
    }

    public void setForeignKeyConstraintsEnabled(boolean enable) {
        run("PRAGMA foreign_keys = " + (enable ? "ON" : "OFF"), null);
    }

    public boolean enableWriteAheadLogging() {
        return false;
    }

    public void disableWriteAheadLogging() {
    }

    public boolean isWriteAheadLoggingEnabled() {
        return false;
    }

    public void setLocale(Locale locale) {
    }

    public void setMaxSqlCacheSize(int cacheSize) {
    }

    public boolean isDatabaseIntegrityOk() {
        Cursor found = find("PRAGMA integrity_check(1)", null);
        return found.moveToFirst() && "ok".equalsIgnoreCase(found.getString(0));
    }

    public String getPath() {
        return path == null ? ":memory:" : path;
    }

    public boolean isOpen() {
        return handle != 0;
    }

    public boolean isReadOnly() {
        return readOnly;
    }

    protected void onAllReferencesReleased() {
        if (handle != 0) {
            Host.dbClose(handle);
            handle = 0;
            depth = 0;
        }
    }

    public static String findEditTable(String tables) {
        if (tables == null || tables.length() == 0) {
            throw new IllegalStateException("Invalid tables");
        }
        int space = tables.indexOf(' ');
        int comma = tables.indexOf(',');
        if (space > 0 && (space < comma || comma < 0)) {
            return tables.substring(0, space);
        } else if (comma > 0 && (comma < space || space < 0)) {
            return tables.substring(0, comma);
        }
        return tables;
    }

    @Override
    public String toString() {
        return "SQLiteDatabase: " + getPath();
    }
}
