/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.database.DataSetObserver;
import android.util.AttributeSet;
import android.view.View;
import dev.meari.android.Host;

/** 항목 가운데 고른 하나만 보여 주는 뷰의 공통 부분. */
public abstract class AbsSpinner extends AdapterView<SpinnerAdapter> {
    SpinnerAdapter adapter;
    int selected = INVALID_POSITION;
    private View shown;
    private final DataSetObserver observer = new DataSetObserver() {
        @Override
        public void onChanged() {
            if (adapter != null && selected >= adapter.getCount()) {
                selected = adapter.getCount() - 1;
            }
            if (adapter != null && selected < 0 && adapter.getCount() > 0) {
                selected = 0;
            }
            refresh();
        }
    };

    public AbsSpinner(Context context) {
        super(context);
    }

    public AbsSpinner(Context context, AttributeSet attrs) {
        super(context, attrs);
        String[] entries = Host.attrArray(attrs, "entries");
        if (entries != null) {
            ArrayAdapter<CharSequence> made =
                    new ArrayAdapter<CharSequence>(context, 0x01090008, entries);
            made.setDropDownViewResource(0x01090009);
            setAdapter(made);
        }
    }

    public AbsSpinner(Context context, AttributeSet attrs, int defStyle) {
        this(context, attrs);
    }

    public SpinnerAdapter getAdapter() {
        return adapter;
    }

    public void setAdapter(SpinnerAdapter adapter) {
        if (this.adapter != null) {
            this.adapter.unregisterDataSetObserver(observer);
        }
        this.adapter = adapter;
        selected = adapter != null && adapter.getCount() > 0 ? 0 : INVALID_POSITION;
        if (adapter != null) {
            adapter.registerDataSetObserver(observer);
        }
        refresh();
    }

    /** 고른 항목의 뷰를 다시 받아 보여 준다. */
    void refresh() {
        removeAllViews();
        shown = null;
        if (adapter != null && selected >= 0 && selected < adapter.getCount()) {
            shown = adapter.getView(selected, null, this);
            addView(shown);
        }
        requestLayout();
    }

    void select(int position, boolean notify) {
        if (adapter == null || position < 0 || position >= adapter.getCount()) {
            return;
        }
        boolean changed = position != selected;
        selected = position;
        refresh();
        if (changed && notify && onItemSelectedListener != null) {
            onItemSelectedListener.onItemSelected(this, shown, position,
                    adapter.getItemId(position));
        }
    }

    public void setSelection(int position) {
        select(position, true);
    }

    public void setSelection(int position, boolean animate) {
        select(position, true);
    }

    @Override
    public int getSelectedItemPosition() {
        return selected;
    }

    public View getSelectedView() {
        return shown;
    }
}
