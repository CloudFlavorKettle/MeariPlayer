/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database;

/** 커서의 공통 부분: 지금 줄의 자리와 옮기기. */
public abstract class AbstractCursor implements Cursor {
    protected int mPos = -1;
    protected boolean mClosed;
    private final DataSetObservable observers = new DataSetObservable();

    public abstract int getCount();

    public abstract String[] getColumnNames();

    public abstract String getString(int column);

    public abstract short getShort(int column);

    public abstract int getInt(int column);

    public abstract long getLong(int column);

    public abstract float getFloat(int column);

    public abstract double getDouble(int column);

    public abstract boolean isNull(int column);

    public int getType(int column) {
        return FIELD_TYPE_STRING;
    }

    public byte[] getBlob(int column) {
        throw new UnsupportedOperationException("getBlob is not supported");
    }

    public int getColumnCount() {
        return getColumnNames().length;
    }

    public void deactivate() {
        observers.notifyInvalidated();
    }

    public boolean requery() {
        observers.notifyChanged();
        return true;
    }

    public boolean isClosed() {
        return mClosed;
    }

    private android.net.Uri notificationUri;

    public void setNotificationUri(android.content.ContentResolver cr, android.net.Uri uri) {
        notificationUri = uri;
    }

    public android.net.Uri getNotificationUri() {
        return notificationUri;
    }

    public void close() {
        mClosed = true;
        observers.notifyInvalidated();
    }

    public boolean onMove(int oldPosition, int newPosition) {
        return true;
    }

    public final int getPosition() {
        return mPos;
    }

    public final boolean moveToPosition(int position) {
        int count = getCount();
        if (position >= count) {
            mPos = count;
            return false;
        }
        if (position < 0) {
            mPos = -1;
            return false;
        }
        if (position == mPos) {
            return true;
        }
        if (!onMove(mPos, position)) {
            mPos = -1;
            return false;
        }
        mPos = position;
        return true;
    }

    public final boolean move(int offset) {
        return moveToPosition(mPos + offset);
    }

    public final boolean moveToFirst() {
        return moveToPosition(0);
    }

    public final boolean moveToLast() {
        return moveToPosition(getCount() - 1);
    }

    public final boolean moveToNext() {
        return moveToPosition(mPos + 1);
    }

    public final boolean moveToPrevious() {
        return moveToPosition(mPos - 1);
    }

    public final boolean isFirst() {
        return mPos == 0 && getCount() != 0;
    }

    public final boolean isLast() {
        int count = getCount();
        return mPos == count - 1 && count != 0;
    }

    public final boolean isBeforeFirst() {
        return getCount() == 0 || mPos == -1;
    }

    public final boolean isAfterLast() {
        return getCount() == 0 || mPos == getCount();
    }

    public int getColumnIndex(String columnName) {
        // "표.칸"으로 물으면 칸 이름만 본다.
        int dot = columnName.lastIndexOf('.');
        if (dot != -1) {
            columnName = columnName.substring(dot + 1);
        }
        String[] names = getColumnNames();
        for (int i = 0; i < names.length; i++) {
            if (names[i].equalsIgnoreCase(columnName)) {
                return i;
            }
        }
        return -1;
    }

    public int getColumnIndexOrThrow(String columnName) {
        int index = getColumnIndex(columnName);
        if (index < 0) {
            throw new IllegalArgumentException("column '" + columnName + "' does not exist");
        }
        return index;
    }

    public String getColumnName(int columnIndex) {
        return getColumnNames()[columnIndex];
    }

    /** 자료가 바뀐 것을 지켜보기: 메아리의 커서는 바뀐 것을 알리지 않아 받기만 한다. */
    public void registerContentObserver(ContentObserver observer) {
    }

    public void unregisterContentObserver(ContentObserver observer) {
    }

    public void registerDataSetObserver(DataSetObserver observer) {
        observers.registerObserver(observer);
    }

    public void unregisterDataSetObserver(DataSetObserver observer) {
        observers.unregisterObserver(observer);
    }

    /** 지금 자리가 줄 위인지 확인한다. */
    protected void checkPosition() {
        if (mPos == -1 || mPos == getCount()) {
            throw new CursorIndexOutOfBoundsException(mPos, getCount());
        }
    }
}
