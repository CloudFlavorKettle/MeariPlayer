/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database.sqlite;

import android.content.Context;
import android.database.DatabaseErrorHandler;

/**
 * 데이터베이스를 처음 쓸 때 만들고, 앱의 판이 오르면 고치게 해 주는 것. 앱이 물려받아
 * onCreate·onUpgrade를 채운다.
 */
public abstract class SQLiteOpenHelper {
    private final Context context;
    private final String name;
    private final int newVersion;
    private SQLiteDatabase database;
    private boolean initializing;

    public SQLiteOpenHelper(Context context, String name, SQLiteDatabase.CursorFactory factory,
            int version) {
        this(context, name, factory, version, null);
    }

    public SQLiteOpenHelper(Context context, String name, SQLiteDatabase.CursorFactory factory,
            int version, DatabaseErrorHandler errorHandler) {
        if (version < 1) {
            throw new IllegalArgumentException("Version must be >= 1, was " + version);
        }
        this.context = context;
        this.name = name;
        this.newVersion = version;
    }

    public String getDatabaseName() {
        return name;
    }

    public void setWriteAheadLoggingEnabled(boolean enabled) {
    }

    public SQLiteDatabase getWritableDatabase() {
        return getDatabase();
    }

    public SQLiteDatabase getReadableDatabase() {
        return getDatabase();
    }

    private SQLiteDatabase getDatabase() {
        if (database != null) {
            if (database.isOpen()) {
                return database;
            }
            database = null;
        }
        if (initializing) {
            throw new IllegalStateException("getDatabase called recursively");
        }
        SQLiteDatabase db = null;
        try {
            initializing = true;
            // 이름이 없으면 메모리 안에만 있는 데이터베이스다.
            db = name == null
                    ? SQLiteDatabase.create(null)
                    : context.openOrCreateDatabase(name, 0, null);
            onConfigure(db);
            int version = db.getVersion();
            if (version != newVersion) {
                db.beginTransaction();
                try {
                    if (version == 0) {
                        onCreate(db);
                    } else if (version > newVersion) {
                        onDowngrade(db, version, newVersion);
                    } else {
                        onUpgrade(db, version, newVersion);
                    }
                    db.setVersion(newVersion);
                    db.setTransactionSuccessful();
                } finally {
                    db.endTransaction();
                }
            }
            onOpen(db);
            database = db;
            return db;
        } finally {
            initializing = false;
            if (db != null && db != database) {
                db.close();
            }
        }
    }

    public void close() {
        if (initializing) {
            throw new IllegalStateException("Closed during initialization");
        }
        if (database != null && database.isOpen()) {
            database.close();
            database = null;
        }
    }

    public void onConfigure(SQLiteDatabase db) {
    }

    public abstract void onCreate(SQLiteDatabase db);

    public abstract void onUpgrade(SQLiteDatabase db, int oldVersion, int newVersion);

    public void onDowngrade(SQLiteDatabase db, int oldVersion, int newVersion) {
        throw new SQLiteException("Can't downgrade database from version " + oldVersion + " to "
                + newVersion);
    }

    public void onOpen(SQLiteDatabase db) {
    }
}
