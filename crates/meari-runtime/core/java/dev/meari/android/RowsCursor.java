/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.android;

import android.database.AbstractCursor;
import android.database.sqlite.SQLiteException;

/**
 * 데이터베이스가 찾아 준 줄들을 읽는 커서. 줄들은 찾을 때 한꺼번에 가져와 들고 있는다.
 * 칸의 값은 런타임이 넘겨준 모양 그대로다: null, String, byte[], 길이 1인 long[]·double[].
 */
public final class RowsCursor extends AbstractCursor {
    private final String[] columns;
    private final Object[] rows;

    /** `result`: 첫 칸은 칸 이름들, 그 뒤는 줄마다 Object[]. */
    public RowsCursor(Object[] result) {
        this.columns = (String[]) result[0];
        this.rows = result;
    }

    private Object cell(int column) {
        checkPosition();
        Object[] row = (Object[]) rows[mPos + 1];
        if (column < 0 || column >= row.length) {
            throw new IllegalStateException("Couldn't read row " + mPos + ", col " + column);
        }
        return row[column];
    }

    public int getCount() {
        return rows.length - 1;
    }

    public String[] getColumnNames() {
        return columns;
    }

    public String getString(int column) {
        Object value = cell(column);
        if (value == null) {
            return null;
        }
        if (value instanceof String) {
            return (String) value;
        }
        if (value instanceof long[]) {
            return Long.toString(((long[]) value)[0]);
        }
        if (value instanceof double[]) {
            return Double.toString(((double[]) value)[0]);
        }
        throw new SQLiteException("unknown error (code 0): Unable to convert BLOB to string");
    }

    public long getLong(int column) {
        Object value = cell(column);
        if (value == null) {
            return 0;
        }
        if (value instanceof long[]) {
            return ((long[]) value)[0];
        }
        if (value instanceof double[]) {
            return (long) ((double[]) value)[0];
        }
        if (value instanceof String) {
            return (long) leadingNumber((String) value);
        }
        throw new SQLiteException("unknown error (code 0): Unable to convert BLOB to long");
    }

    public double getDouble(int column) {
        Object value = cell(column);
        if (value == null) {
            return 0.0;
        }
        if (value instanceof long[]) {
            return (double) ((long[]) value)[0];
        }
        if (value instanceof double[]) {
            return ((double[]) value)[0];
        }
        if (value instanceof String) {
            return leadingNumber((String) value);
        }
        throw new SQLiteException("unknown error (code 0): Unable to convert BLOB to double");
    }

    /** 글의 앞머리에 있는 수. 수로 시작하지 않으면 0 (SQLite와 같다). */
    private static double leadingNumber(String text) {
        String s = text.trim();
        int end = 0;
        boolean dot = false;
        boolean digit = false;
        while (end < s.length()) {
            char c = s.charAt(end);
            if (c >= '0' && c <= '9') {
                digit = true;
            } else if (c == '.' && !dot) {
                dot = true;
            } else if (!((c == '-' || c == '+') && end == 0)) {
                break;
            }
            end++;
        }
        if (!digit) {
            return 0.0;
        }
        try {
            if (!dot) {
                return (double) Long.parseLong(s.charAt(0) == '+' ? s.substring(1, end)
                        : s.substring(0, end));
            }
            return Double.parseDouble(s.substring(0, end));
        } catch (NumberFormatException e) {
            return 0.0;
        }
    }

    public short getShort(int column) {
        return (short) getLong(column);
    }

    public int getInt(int column) {
        return (int) getLong(column);
    }

    public float getFloat(int column) {
        return (float) getDouble(column);
    }

    public byte[] getBlob(int column) {
        Object value = cell(column);
        if (value == null) {
            return null;
        }
        if (value instanceof byte[]) {
            return (byte[]) value;
        }
        if (value instanceof String) {
            return ((String) value).getBytes();
        }
        throw new SQLiteException("unknown error (code 0): Unable to convert to BLOB");
    }

    public int getType(int column) {
        Object value = cell(column);
        if (value == null) {
            return FIELD_TYPE_NULL;
        }
        if (value instanceof long[]) {
            return FIELD_TYPE_INTEGER;
        }
        if (value instanceof double[]) {
            return FIELD_TYPE_FLOAT;
        }
        if (value instanceof byte[]) {
            return FIELD_TYPE_BLOB;
        }
        return FIELD_TYPE_STRING;
    }

    public boolean isNull(int column) {
        return cell(column) == null;
    }
}
