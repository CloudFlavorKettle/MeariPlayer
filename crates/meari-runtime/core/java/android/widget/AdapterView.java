/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.util.AttributeSet;
import android.view.View;

/**
 * 어댑터가 내주는 항목들을 보여 주는 뷰의 공통 부분.
 * 폰에서는 ViewGroup 바로 아래지만, 메아리에서는 밀어 볼 수 있는 뷰(ScrollView) 아래에 둔다.
 */
public abstract class AdapterView<T extends Adapter> extends ScrollView {
    public static final int INVALID_POSITION = -1;
    public static final long INVALID_ROW_ID = Long.MIN_VALUE;

    public interface OnItemClickListener {
        void onItemClick(AdapterView<?> parent, View view, int position, long id);
    }

    public interface OnItemLongClickListener {
        boolean onItemLongClick(AdapterView<?> parent, View view, int position, long id);
    }

    public interface OnItemSelectedListener {
        void onItemSelected(AdapterView<?> parent, View view, int position, long id);

        void onNothingSelected(AdapterView<?> parent);
    }

    OnItemClickListener onItemClickListener;
    OnItemLongClickListener onItemLongClickListener;
    OnItemSelectedListener onItemSelectedListener;
    private View emptyView;

    public AdapterView(Context context) {
        super(context);
    }

    public AdapterView(Context context, AttributeSet attrs) {
        super(context, attrs);
    }

    public AdapterView(Context context, AttributeSet attrs, int defStyle) {
        super(context, attrs, defStyle);
    }

    public abstract T getAdapter();

    public abstract void setAdapter(T adapter);

    public abstract void setSelection(int position);

    public abstract View getSelectedView();

    public void setOnItemClickListener(OnItemClickListener listener) {
        onItemClickListener = listener;
    }

    public final OnItemClickListener getOnItemClickListener() {
        return onItemClickListener;
    }

    public void setOnItemLongClickListener(OnItemLongClickListener listener) {
        onItemLongClickListener = listener;
    }

    public void setOnItemSelectedListener(OnItemSelectedListener listener) {
        onItemSelectedListener = listener;
    }

    public boolean performItemClick(View view, int position, long id) {
        if (onItemClickListener != null) {
            onItemClickListener.onItemClick(this, view, position, id);
            return true;
        }
        return false;
    }

    public int getCount() {
        T adapter = getAdapter();
        return adapter == null ? 0 : adapter.getCount();
    }

    public Object getItemAtPosition(int position) {
        T adapter = getAdapter();
        return adapter == null || position < 0 ? null : adapter.getItem(position);
    }

    public long getItemIdAtPosition(int position) {
        T adapter = getAdapter();
        return adapter == null || position < 0 ? INVALID_ROW_ID : adapter.getItemId(position);
    }

    public int getSelectedItemPosition() {
        return INVALID_POSITION;
    }

    public long getSelectedItemId() {
        return getItemIdAtPosition(getSelectedItemPosition());
    }

    public Object getSelectedItem() {
        return getItemAtPosition(getSelectedItemPosition());
    }

    public int getFirstVisiblePosition() {
        return 0;
    }

    public int getLastVisiblePosition() {
        return getCount() - 1;
    }

    /** 항목이 하나도 없을 때 대신 보여 줄 뷰. */
    public void setEmptyView(View emptyView) {
        this.emptyView = emptyView;
        updateEmpty();
    }

    public View getEmptyView() {
        return emptyView;
    }

    void updateEmpty() {
        if (emptyView != null) {
            boolean empty = getCount() == 0;
            emptyView.setVisibility(empty ? View.VISIBLE : View.GONE);
            setVisibility(empty ? View.GONE : View.VISIBLE);
        }
    }
}
