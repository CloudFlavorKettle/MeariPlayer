package dev.meari.ledger;

import android.app.Activity;
import android.content.ContentValues;
import android.content.Context;
import android.database.Cursor;
import android.database.sqlite.SQLiteConstraintException;
import android.database.sqlite.SQLiteDatabase;
import android.database.sqlite.SQLiteException;
import android.database.sqlite.SQLiteOpenHelper;
import android.database.sqlite.SQLiteStatement;
import android.os.Bundle;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

/**
 * 데이터베이스 테스트 앱: 장부에 줄을 넣고, 고치고, 지우고, 묶어서 넣었다 되돌린다.
 * 넣은 것은 앱 폴더의 databases/ledger.db에 남아 다시 켜도 보인다.
 */
public class LedgerActivity extends Activity {
    /** 장부 데이터베이스. 처음 쓸 때 표를 만든다. */
    static class Book extends SQLiteOpenHelper {
        Book(Context context) {
            super(context, "ledger.db", null, 2);
        }

        @Override
        public void onCreate(SQLiteDatabase db) {
            db.execSQL("CREATE TABLE entries ("
                    + "_id INTEGER PRIMARY KEY AUTOINCREMENT, "
                    + "title TEXT NOT NULL UNIQUE, "
                    + "amount INTEGER NOT NULL, "
                    + "rate REAL, "
                    + "mark BLOB)");
        }

        @Override
        public void onUpgrade(SQLiteDatabase db, int oldVersion, int newVersion) {
            db.execSQL("DROP TABLE IF EXISTS entries");
            onCreate(db);
        }
    }

    private Book book;
    private TextView status;
    private TextView list;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        book = new Book(this);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        status = new TextView(this);
        root.addView(status);

        LinearLayout row = null;
        String[] names = {"넣기", "고치기", "지우기", "묶어 넣기", "되돌리기", "겹치기", "틀린 명령", "비우기"};
        for (int i = 0; i < names.length; i++) {
            if (i % 3 == 0) {
                row = new LinearLayout(this);
                root.addView(row);
            }
            Button button = new Button(this);
            button.setText(names[i]);
            final int which = i;
            button.setOnClickListener(new View.OnClickListener() {
                public void onClick(View v) {
                    act(which);
                }
            });
            row.addView(button);
        }
        list = new TextView(this);
        root.addView(list);
        setContentView(root);
        show("열림 (판 " + book.getReadableDatabase().getVersion() + ")");
    }

    @Override
    protected void onDestroy() {
        book.close();
        super.onDestroy();
    }

    private long next(SQLiteDatabase db) {
        SQLiteStatement count = db.compileStatement("SELECT COALESCE(MAX(_id), 0) + 1 FROM entries");
        return count.simpleQueryForLong();
    }

    private long add(SQLiteDatabase db, long n) {
        ContentValues values = new ContentValues();
        values.put("title", "항목 " + n);
        values.put("amount", Long.valueOf(n * 100));
        values.put("rate", Double.valueOf(n / 4.0));
        values.put("mark", new byte[] {(byte) n, (byte) -n});
        return db.insertOrThrow("entries", null, values);
    }

    private void act(int which) {
        SQLiteDatabase db = book.getWritableDatabase();
        String said;
        try {
            switch (which) {
                case 0: {
                    long id = add(db, next(db));
                    said = id + "번을 넣음";
                    break;
                }
                case 1: {
                    ContentValues values = new ContentValues();
                    values.put("amount", Integer.valueOf(7));
                    int changed = db.update("entries", values,
                            "_id = (SELECT MAX(_id) FROM entries)", null);
                    said = changed + "줄을 고침";
                    break;
                }
                case 2: {
                    int gone = db.delete("entries", "_id = (SELECT MIN(_id) FROM entries)", null);
                    said = gone + "줄을 지움";
                    break;
                }
                case 3: {
                    db.beginTransaction();
                    try {
                        long n = next(db);
                        add(db, n);
                        add(db, n + 1);
                        add(db, n + 2);
                        db.setTransactionSuccessful();
                    } finally {
                        db.endTransaction();
                    }
                    said = "셋을 묶어 넣음";
                    break;
                }
                case 4: {
                    db.beginTransaction();
                    try {
                        long n = next(db);
                        add(db, n);
                        add(db, n + 1);
                        // 성공했다고 표시하지 않는다: 둘 다 없던 일이 된다.
                    } finally {
                        db.endTransaction();
                    }
                    said = "넣었다가 되돌림";
                    break;
                }
                case 5: {
                    ContentValues values = new ContentValues();
                    values.put("title", "항목 1");
                    values.put("amount", Integer.valueOf(1));
                    db.insertOrThrow("entries", null, values);
                    said = "겹치는 것이 들어감";
                    break;
                }
                case 6: {
                    db.execSQL("SELEKT * FROM entries");
                    said = "틀린 명령이 돌았음";
                    break;
                }
                default: {
                    db.execSQL("DELETE FROM entries WHERE amount >= ?", new Object[] {Integer.valueOf(0)});
                    said = "비움";
                    break;
                }
            }
        } catch (SQLiteConstraintException e) {
            said = "겹쳐서 못 넣음";
        } catch (SQLiteException e) {
            said = "명령이 틀림";
        }
        show(said);
    }

    private void show(String said) {
        SQLiteDatabase db = book.getReadableDatabase();
        Cursor sum = db.rawQuery(
                "SELECT COUNT(*), COALESCE(SUM(amount), 0) FROM entries WHERE amount >= ?",
                new String[] {"0"});
        sum.moveToFirst();
        status.setText(said + " · 줄 " + sum.getInt(0) + "개, 합 " + sum.getLong(1));
        sum.close();

        StringBuilder lines = new StringBuilder();
        Cursor rows = db.query("entries", new String[] {"_id", "title", "amount", "rate", "mark"},
                null, null, null, null, "_id DESC", "5");
        int title = rows.getColumnIndexOrThrow("title");
        while (rows.moveToNext()) {
            byte[] mark = rows.getBlob(4);
            lines.append(rows.getLong(0)).append(": ").append(rows.getString(title))
                    .append(" = ").append(rows.getInt(2))
                    .append(" (").append(rows.getDouble(3)).append(", ")
                    .append(mark == null ? "-" : String.valueOf(mark.length > 1 ? mark[1] : 0))
                    .append(")\n");
        }
        rows.close();
        list.setText(lines.toString());
    }
}
