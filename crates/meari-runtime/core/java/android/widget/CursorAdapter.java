/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.database.Cursor;
import android.view.View;
import android.view.ViewGroup;

/** 찾은 줄들(Cursor)을 목록에 잇는 어댑터. 줄마다 뷰를 만들고(newView) 채운다(bindView). */
public abstract class CursorAdapter extends BaseAdapter {
    public static final int FLAG_AUTO_REQUERY = 1;
    public static final int FLAG_REGISTER_CONTENT_OBSERVER = 2;

    protected Context mContext;
    protected Cursor mCursor;
    protected boolean mDataValid;
    protected int mRowIDColumn = -1;

    public CursorAdapter(Context context, Cursor c) {
        init(context, c);
    }

    public CursorAdapter(Context context, Cursor c, boolean autoRequery) {
        init(context, c);
    }

    public CursorAdapter(Context context, Cursor c, int flags) {
        init(context, c);
    }

    private void init(Context context, Cursor c) {
        mContext = context;
        mCursor = c;
        mDataValid = c != null;
        mRowIDColumn = c == null ? -1 : c.getColumnIndex("_id");
    }

    public abstract View newView(Context context, Cursor cursor, ViewGroup parent);

    public abstract void bindView(View view, Context context, Cursor cursor);

    public View newDropDownView(Context context, Cursor cursor, ViewGroup parent) {
        return newView(context, cursor, parent);
    }

    public Cursor getCursor() {
        return mCursor;
    }

    public int getCount() {
        return mDataValid && mCursor != null ? mCursor.getCount() : 0;
    }

    public Object getItem(int position) {
        if (mDataValid && mCursor != null) {
            mCursor.moveToPosition(position);
            return mCursor;
        }
        return null;
    }

    public long getItemId(int position) {
        if (mDataValid && mCursor != null && mRowIDColumn >= 0
                && mCursor.moveToPosition(position)) {
            return mCursor.getLong(mRowIDColumn);
        }
        return 0;
    }

    public boolean hasStableIds() {
        return true;
    }

    public View getView(int position, View convertView, ViewGroup parent) {
        if (!mDataValid) {
            throw new IllegalStateException(
                    "this should only be called when the cursor is valid");
        }
        if (!mCursor.moveToPosition(position)) {
            throw new IllegalStateException("couldn't move cursor to position " + position);
        }
        View view = convertView == null ? newView(mContext, mCursor, parent) : convertView;
        bindView(view, mContext, mCursor);
        return view;
    }

    public View getDropDownView(int position, View convertView, ViewGroup parent) {
        if (!mDataValid) {
            return null;
        }
        mCursor.moveToPosition(position);
        View view = convertView == null ? newDropDownView(mContext, mCursor, parent)
                : convertView;
        bindView(view, mContext, mCursor);
        return view;
    }

    /** 커서를 바꾸고 전의 것은 닫는다. */
    public void changeCursor(Cursor cursor) {
        Cursor old = swapCursor(cursor);
        if (old != null) {
            old.close();
        }
    }

    /** 커서를 바꾸고 전의 것을 돌려준다 (닫지 않는다). */
    public Cursor swapCursor(Cursor newCursor) {
        if (newCursor == mCursor) {
            return null;
        }
        Cursor old = mCursor;
        mCursor = newCursor;
        if (newCursor != null) {
            mRowIDColumn = newCursor.getColumnIndex("_id");
            mDataValid = true;
            notifyDataSetChanged();
        } else {
            mRowIDColumn = -1;
            mDataValid = false;
            notifyDataSetInvalidated();
        }
        return old;
    }

    public CharSequence convertToString(Cursor cursor) {
        return cursor == null ? "" : cursor.toString();
    }

    public void setFilterQueryProvider(android.widget.FilterQueryProvider provider) {
    }

    protected void onContentChanged() {
    }
}
