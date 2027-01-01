/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database;

import java.util.ArrayList;
import java.util.Iterator;

/** 메모리에 든 줄들을 읽는 커서. 앱이 줄을 직접 넣어 만든다. */
public class MatrixCursor extends AbstractCursor {
    private final String[] columnNames;
    private final ArrayList<Object[]> rows;

    public MatrixCursor(String[] columnNames, int initialCapacity) {
        this.columnNames = columnNames;
        this.rows = new ArrayList<Object[]>(Math.max(initialCapacity, 1));
    }

    public MatrixCursor(String[] columnNames) {
        this(columnNames, 16);
    }

    /** 줄을 한 칸씩 채워 넣는 것. */
    public class RowBuilder {
        private final Object[] row;
        private int index;

        RowBuilder(Object[] row) {
            this.row = row;
        }

        public RowBuilder add(Object columnValue) {
            if (index == row.length) {
                throw new CursorIndexOutOfBoundsException("No more columns left.");
            }
            row[index++] = columnValue;
            return this;
        }

        public RowBuilder add(String columnName, Object value) {
            for (int i = 0; i < columnNames.length; i++) {
                if (columnName.equals(columnNames[i])) {
                    row[i] = value;
                }
            }
            return this;
        }
    }

    public RowBuilder newRow() {
        Object[] row = new Object[columnNames.length];
        rows.add(row);
        return new RowBuilder(row);
    }

    public void addRow(Object[] columnValues) {
        if (columnValues.length != columnNames.length) {
            throw new IllegalArgumentException("columnNames.length = " + columnNames.length
                    + ", columnValues.length = " + columnValues.length);
        }
        rows.add(columnValues.clone());
    }

    public void addRow(Iterable<?> columnValues) {
        Object[] row = new Object[columnNames.length];
        int at = 0;
        Iterator<?> each = columnValues.iterator();
        while (each.hasNext()) {
            if (at == row.length) {
                throw new IllegalArgumentException("columnValues.size() > columnNames.length");
            }
            row[at++] = each.next();
        }
        if (at != row.length) {
            throw new IllegalArgumentException("columnValues.size() < columnNames.length");
        }
        rows.add(row);
    }

    private Object get(int column) {
        if (column < 0 || column >= columnNames.length) {
            throw new CursorIndexOutOfBoundsException("Requested column: " + column
                    + ", # of columns: " + columnNames.length);
        }
        checkPosition();
        return rows.get(mPos)[column];
    }

    public int getCount() {
        return rows.size();
    }

    public String[] getColumnNames() {
        return columnNames;
    }

    public String getString(int column) {
        Object value = get(column);
        return value == null ? null : value.toString();
    }

    public short getShort(int column) {
        return (short) getLong(column);
    }

    public int getInt(int column) {
        return (int) getLong(column);
    }

    public long getLong(int column) {
        Object value = get(column);
        if (value == null) {
            return 0;
        }
        if (value instanceof Number) {
            return ((Number) value).longValue();
        }
        return Long.parseLong(value.toString());
    }

    public float getFloat(int column) {
        return (float) getDouble(column);
    }

    public double getDouble(int column) {
        Object value = get(column);
        if (value == null) {
            return 0.0;
        }
        if (value instanceof Number) {
            return ((Number) value).doubleValue();
        }
        return Double.parseDouble(value.toString());
    }

    public byte[] getBlob(int column) {
        return (byte[]) get(column);
    }

    public int getType(int column) {
        Object value = get(column);
        if (value == null) {
            return FIELD_TYPE_NULL;
        }
        if (value instanceof byte[]) {
            return FIELD_TYPE_BLOB;
        }
        if (value instanceof Float || value instanceof Double) {
            return FIELD_TYPE_FLOAT;
        }
        if (value instanceof Number) {
            return FIELD_TYPE_INTEGER;
        }
        return FIELD_TYPE_STRING;
    }

    public boolean isNull(int column) {
        return get(column) == null;
    }
}
