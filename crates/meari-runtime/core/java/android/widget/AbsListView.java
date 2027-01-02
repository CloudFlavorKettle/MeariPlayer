/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.database.DataSetObserver;
import android.graphics.drawable.Drawable;
import android.util.AttributeSet;
import android.util.SparseBooleanArray;
import android.view.View;
import android.view.ViewGroup;
import dev.meari.android.Host;
import java.util.ArrayList;

/**
 * 목록(ListView)과 격자(GridView)의 공통 부분. 항목의 뷰는 어댑터가 바뀔 때 한꺼번에
 * 모두 만든다 (폰처럼 보이는 것만 만들고 다시 쓰지는 않는다).
 */
public abstract class AbsListView extends AdapterView<ListAdapter> {
    public static final int TRANSCRIPT_MODE_DISABLED = 0;
    public static final int TRANSCRIPT_MODE_NORMAL = 1;
    public static final int TRANSCRIPT_MODE_ALWAYS_SCROLL = 2;
    public static final int CHOICE_MODE_NONE = 0;
    public static final int CHOICE_MODE_SINGLE = 1;
    public static final int CHOICE_MODE_MULTIPLE = 2;
    public static final int CHOICE_MODE_MULTIPLE_MODAL = 3;

    public static class LayoutParams extends ViewGroup.LayoutParams {
        public LayoutParams(int width, int height) {
            super(width, height);
        }

        public LayoutParams(int width, int height, int viewType) {
            super(width, height);
        }

        public LayoutParams(ViewGroup.LayoutParams source) {
            super(source);
        }
    }

    /** 여러 개를 고르는 방식에서 고른 것이 바뀔 때 듣는 것. 메아리에는 그 방식이 없어 부르지 않는다. */
    public interface MultiChoiceModeListener extends android.view.ActionMode.Callback {
        void onItemCheckedStateChanged(android.view.ActionMode mode, int position, long id,
                boolean checked);
    }

    public void setMultiChoiceModeListener(MultiChoiceModeListener listener) {
        if (listener != null) {
            dev.meari.android.Host.notice("AbsListView.setMultiChoiceModeListener");
        }
    }

    public interface OnScrollListener {
        int SCROLL_STATE_IDLE = 0;
        int SCROLL_STATE_TOUCH_SCROLL = 1;
        int SCROLL_STATE_FLING = 2;

        void onScrollStateChanged(AbsListView view, int scrollState);

        void onScroll(AbsListView view, int firstVisibleItem, int visibleItemCount,
                int totalItemCount);
    }

    ListAdapter adapter;
    /** 항목들을 담는 곳. */
    final LinearLayout rows;
    /** 항목의 뷰들 (어댑터가 내준 것). */
    final ArrayList<View> items = new ArrayList<View>();
    private final DataSetObserver observer = new DataSetObserver() {
        @Override
        public void onChanged() {
            dataChanged();
        }

        @Override
        public void onInvalidated() {
            dataChanged();
        }
    };
    private boolean rebuildPosted;
    private int choiceMode;
    private SparseBooleanArray checked = new SparseBooleanArray();
    private int transcriptMode;
    private boolean stackFromBottom;
    int dividerHeight = 1;
    int dividerColor;
    private final Context context;

    public AbsListView(Context context) {
        super(context);
        this.context = context;
        rows = makeRows(context);
    }

    public AbsListView(Context context, AttributeSet attrs) {
        super(context, attrs);
        this.context = context;
        rows = makeRows(context);
        String mode = Host.attr(attrs, "choiceMode");
        if (mode != null) {
            choiceMode = Integer.parseInt(mode);
        }
        stackFromBottom = "true".equals(Host.attr(attrs, "stackFromBottom"));
        String transcript = Host.attr(attrs, "transcriptMode");
        if (transcript != null) {
            transcriptMode = Integer.parseInt(transcript);
        }
    }

    public AbsListView(Context context, AttributeSet attrs, int defStyle) {
        this(context, attrs);
    }

    private LinearLayout makeRows(Context context) {
        LinearLayout rows = new LinearLayout(context);
        rows.setOrientation(LinearLayout.VERTICAL);
        super.addView(rows);
        dividerColor = Host.dividerColor();
        return rows;
    }

    Context context() {
        return context;
    }

    public ListAdapter getAdapter() {
        return adapter;
    }

    public void setAdapter(ListAdapter adapter) {
        if (this.adapter != null) {
            this.adapter.unregisterDataSetObserver(observer);
        }
        this.adapter = adapter;
        checked.clear();
        if (adapter != null) {
            adapter.registerDataSetObserver(observer);
        }
        rebuild();
    }

    /** 자료가 바뀌었다: 잇달아 여러 번 바뀌어도 한 번만 다시 만들게 main의 줄에 맡긴다. */
    private void dataChanged() {
        if (!rebuildPosted) {
            rebuildPosted = true;
            post(new Runnable() {
                public void run() {
                    rebuild();
                }
            });
        }
    }

    /** 항목들을 놓는다 (목록은 한 줄에 하나, 격자는 여러 개). */
    abstract void arrange();

    /** 어댑터에서 항목의 뷰를 모두 새로 받아 놓는다. */
    /**
     * 앱이 알리지 않고 어댑터의 내용을 바꿨으면 목록을 다시 만든다. 폰에서는 목록이 자리를
     * 잡을 때마다 항목 수를 다시 세므로, 알리지 않고 항목을 더하는 앱도 제대로 보인다.
     */
    void sync() {
        if (!rebuilding && adapter != null && adapter.getCount() != items.size()) {
            rebuild();
        }
    }

    @Override
    public void requestLayout() {
        super.requestLayout();
        // 부모의 생성자가 부를 때는 아직 준비되지 않았다.
        if (items != null) {
            sync();
        }
    }

    @Override
    public void invalidate() {
        super.invalidate();
        if (items != null) {
            sync();
        }
    }

    private boolean rebuilding;

    void rebuild() {
        rebuildPosted = false;
        rebuilding = true;
        try {
            rebuildRows();
        } finally {
            rebuilding = false;
        }
    }

    private void rebuildRows() {
        rows.removeAllViews();
        items.clear();
        int count = adapter == null ? 0 : adapter.getCount();
        for (int position = 0; position < count; position++) {
            View item = adapter.getView(position, null, this);
            if (item instanceof Checkable) {
                ((Checkable) item).setChecked(checked.get(position));
                if (item instanceof CheckedTextView) {
                    ((CheckedTextView) item).setRound(choiceMode == CHOICE_MODE_SINGLE);
                }
            }
            items.add(item);
        }
        arrange();
        updateEmpty();
        if (transcriptMode != TRANSCRIPT_MODE_DISABLED || stackFromBottom) {
            scrollTo(0, 1 << 22);
        }
        requestLayout();
    }

    /** 항목 하나를 누를 수 있는 틀에 담는다. */
    View frame(final int position) {
        final View item = items.get(position);
        FrameLayout frame = new FrameLayout(context);
        if (!Host.hasLayout(item)) {
            Host.layout(item, -1, -2, 0, 0);
        }
        frame.addView(item);
        if (adapter.isEnabled(position)) {
            frame.setOnClickListener(new View.OnClickListener() {
                public void onClick(View v) {
                    performItemClick(item, position, adapter.getItemId(position));
                }
            });
            frame.setOnLongClickListener(new View.OnLongClickListener() {
                public boolean onLongClick(View v) {
                    return onItemLongClickListener != null
                            && onItemLongClickListener.onItemLongClick(
                                    AbsListView.this, item, position, adapter.getItemId(position));
                }
            });
        }
        return frame;
    }

    @Override
    public boolean performItemClick(View view, int position, long id) {
        if (choiceMode == CHOICE_MODE_SINGLE) {
            setItemChecked(position, true);
        } else if (choiceMode != CHOICE_MODE_NONE) {
            setItemChecked(position, !checked.get(position));
        }
        boolean handled = super.performItemClick(view, position, id);
        return handled || choiceMode != CHOICE_MODE_NONE;
    }

    public void setChoiceMode(int choiceMode) {
        this.choiceMode = choiceMode;
        for (int i = 0; i < items.size(); i++) {
            if (items.get(i) instanceof CheckedTextView) {
                ((CheckedTextView) items.get(i)).setRound(choiceMode == CHOICE_MODE_SINGLE);
            }
        }
    }

    public int getChoiceMode() {
        return choiceMode;
    }

    public void setItemChecked(int position, boolean value) {
        if (choiceMode == CHOICE_MODE_NONE) {
            return;
        }
        if (choiceMode == CHOICE_MODE_SINGLE) {
            checked.clear();
            if (value) {
                checked.put(position, true);
            }
        } else {
            checked.put(position, value);
        }
        for (int i = 0; i < items.size(); i++) {
            if (items.get(i) instanceof Checkable) {
                ((Checkable) items.get(i)).setChecked(checked.get(i));
            }
        }
    }

    public boolean isItemChecked(int position) {
        return choiceMode != CHOICE_MODE_NONE && checked.get(position);
    }

    public int getCheckedItemPosition() {
        if (choiceMode == CHOICE_MODE_SINGLE) {
            for (int i = 0; i < checked.size(); i++) {
                if (checked.valueAt(i)) {
                    return checked.keyAt(i);
                }
            }
        }
        return INVALID_POSITION;
    }

    public SparseBooleanArray getCheckedItemPositions() {
        return choiceMode == CHOICE_MODE_NONE ? null : checked;
    }

    public int getCheckedItemCount() {
        int count = 0;
        for (int i = 0; i < checked.size(); i++) {
            if (checked.valueAt(i)) {
                count++;
            }
        }
        return count;
    }

    public void clearChoices() {
        checked.clear();
        for (int i = 0; i < items.size(); i++) {
            if (items.get(i) instanceof Checkable) {
                ((Checkable) items.get(i)).setChecked(false);
            }
        }
    }

    public void setTranscriptMode(int mode) {
        transcriptMode = mode;
    }

    public int getTranscriptMode() {
        return transcriptMode;
    }

    public void setStackFromBottom(boolean stackFromBottom) {
        this.stackFromBottom = stackFromBottom;
        if (stackFromBottom) {
            scrollTo(0, 1 << 22);
        }
    }

    public boolean isStackFromBottom() {
        return stackFromBottom;
    }

    /** 그 항목이 맨 위에 오게 민다. 자리는 화면을 한 번 그린 뒤에야 알 수 있다. */
    /** 그 줄이 위에서 y만큼 떨어진 곳에 오게 민다. 메아리는 그 줄이 보이게만 한다. */
    public void setSelectionFromTop(int position, int y) {
        setSelection(position);
    }

    public void smoothScrollToPositionFromTop(int position, int offset) {
        setSelection(position);
    }

    public void smoothScrollToPositionFromTop(int position, int offset, int duration) {
        setSelection(position);
    }

    public void setSelection(final int position) {
        sync();
        if (position <= 0) {
            scrollTo(0, 0);
        } else if (position >= items.size() - 1) {
            scrollTo(0, 1 << 22);
        } else {
            post(new Runnable() {
                public void run() {
                    View frame = (View) items.get(position).getParent();
                    View row = frame;
                    while (row != null && row.getParent() != rows) {
                        row = (View) row.getParent();
                    }
                    if (row != null) {
                        scrollTo(0, row.getTop());
                    }
                }
            });
        }
    }

    public void smoothScrollToPosition(int position) {
        setSelection(position);
    }

    public View getSelectedView() {
        return null;
    }

    public void setOnScrollListener(OnScrollListener listener) {
        Host.notice("AbsListView.setOnScrollListener");
    }

    public void setFastScrollEnabled(boolean enabled) {
    }

    public void setTextFilterEnabled(boolean enabled) {
    }

    public void setCacheColorHint(int color) {
    }

    public void setSelector(int resource) {
    }

    public void setSelector(Drawable selector) {
    }

    public void setDrawSelectorOnTop(boolean onTop) {
    }

    public void setScrollingCacheEnabled(boolean enabled) {
    }

    public void invalidateViews() {
        rebuild();
    }

    /** 항목의 뷰 (어댑터가 내준 것). 폰과 달리 보이지 않는 항목의 것도 센다. */
    @Override
    public int getChildCount() {
        return items.size();
    }

    @Override
    public View getChildAt(int index) {
        return index >= 0 && index < items.size() ? items.get(index) : null;
    }

    public int getPositionForView(View view) {
        for (View at = view; at != null; ) {
            int index = items.indexOf(at);
            if (index >= 0) {
                return index;
            }
            Object parent = at.getParent();
            at = parent instanceof View ? (View) parent : null;
        }
        return INVALID_POSITION;
    }
}
