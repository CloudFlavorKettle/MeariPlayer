/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.database.Cursor;
import android.view.View;

/** 커서의 칸 이름들을 화면 XML의 뷰 번호들에 하나씩 이어 채우는 어댑터. */
public class SimpleCursorAdapter extends ResourceCursorAdapter {
    public interface ViewBinder {
        boolean setViewValue(View view, Cursor cursor, int columnIndex);
    }

    public interface CursorToStringConverter {
        CharSequence convertToString(Cursor cursor);
    }

    protected int[] mFrom;
    protected int[] mTo;
    private String[] originalFrom;
    private ViewBinder binder;
    private CursorToStringConverter converter;
    private int stringColumn = -1;

    public SimpleCursorAdapter(Context context, int layout, Cursor c, String[] from, int[] to) {
        super(context, layout, c);
        mTo = to;
        originalFrom = from;
        findColumns(c, from);
    }

    public SimpleCursorAdapter(Context context, int layout, Cursor c, String[] from, int[] to,
            int flags) {
        this(context, layout, c, from, to);
    }

    private void findColumns(Cursor c, String[] from) {
        if (c == null || from == null) {
            mFrom = null;
            return;
        }
        mFrom = new int[from.length];
        for (int i = 0; i < from.length; i++) {
            mFrom[i] = c.getColumnIndexOrThrow(from[i]);
        }
    }

    public void bindView(View view, Context context, Cursor cursor) {
        if (mFrom == null || mTo == null) {
            return;
        }
        for (int i = 0; i < mTo.length && i < mFrom.length; i++) {
            View v = view.findViewById(mTo[i]);
            if (v == null) {
                continue;
            }
            if (binder != null && binder.setViewValue(v, cursor, mFrom[i])) {
                continue;
            }
            String text = cursor.getString(mFrom[i]);
            if (text == null) {
                text = "";
            }
            if (v instanceof TextView) {
                setViewText((TextView) v, text);
            } else if (v instanceof ImageView) {
                setViewImage((ImageView) v, text);
            } else {
                throw new IllegalStateException(v.getClass().getName() + " is not a "
                        + " view that can be bounds by this SimpleCursorAdapter");
            }
        }
    }

    public ViewBinder getViewBinder() {
        return binder;
    }

    public void setViewBinder(ViewBinder viewBinder) {
        binder = viewBinder;
    }

    public void setViewImage(ImageView v, String value) {
        try {
            v.setImageResource(Integer.parseInt(value));
        } catch (NumberFormatException e) {
            dev.meari.android.Host.notice("SimpleCursorAdapter (주소로 적힌 그림)");
        }
    }

    public void setViewText(TextView v, String text) {
        v.setText(text);
    }

    public int getStringConversionColumn() {
        return stringColumn;
    }

    public void setStringConversionColumn(int stringConversionColumn) {
        stringColumn = stringConversionColumn;
    }

    public CursorToStringConverter getCursorToStringConverter() {
        return converter;
    }

    public void setCursorToStringConverter(CursorToStringConverter cursorToStringConverter) {
        converter = cursorToStringConverter;
    }

    public CharSequence convertToString(Cursor cursor) {
        if (converter != null) {
            return converter.convertToString(cursor);
        }
        if (stringColumn > -1) {
            return cursor.getString(stringColumn);
        }
        return super.convertToString(cursor);
    }

    public Cursor swapCursor(Cursor c) {
        findColumns(c, originalFrom);
        return super.swapCursor(c);
    }

    public void changeCursorAndColumns(Cursor c, String[] from, int[] to) {
        originalFrom = from;
        mTo = to;
        findColumns(c, from);
        super.changeCursor(c);
    }
}
