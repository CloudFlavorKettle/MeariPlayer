/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.graphics.drawable.ColorDrawable;
import android.graphics.drawable.Drawable;
import android.util.AttributeSet;
import android.view.View;
import dev.meari.android.Host;
import java.util.ArrayList;

/** 항목을 세로로 한 줄에 하나씩 늘어놓고 밀어 보는 목록. */
public class ListView extends AbsListView {
    private final ArrayList<View> headers = new ArrayList<View>();
    private final ArrayList<View> footers = new ArrayList<View>();

    public ListView(Context context) {
        super(context);
    }

    public ListView(Context context, AttributeSet attrs) {
        super(context, attrs);
        String height = Host.attr(attrs, "dividerHeight");
        if (height != null) {
            dividerHeight = (int) Float.parseFloat(height);
        }
    }

    public ListView(Context context, AttributeSet attrs, int defStyle) {
        this(context, attrs);
    }

    @Override
    void arrange() {
        for (int i = 0; i < headers.size(); i++) {
            rows.addView(headers.get(i));
        }
        for (int position = 0; position < items.size(); position++) {
            if (position > 0 && dividerHeight > 0) {
                View divider = new View(context());
                divider.setBackgroundColor(dividerColor);
                Host.layout(divider, -1, dividerHeight, 0, 0);
                rows.addView(divider);
            }
            rows.addView(frame(position));
        }
        for (int i = 0; i < footers.size(); i++) {
            rows.addView(footers.get(i));
        }
    }

    public void addHeaderView(View view) {
        headers.add(view);
        rebuild();
    }

    public void addHeaderView(View view, Object data, boolean isSelectable) {
        addHeaderView(view);
    }

    public void addFooterView(View view) {
        footers.add(view);
        rebuild();
    }

    public void addFooterView(View view, Object data, boolean isSelectable) {
        addFooterView(view);
    }

    public boolean removeHeaderView(View view) {
        boolean removed = headers.remove(view);
        rebuild();
        return removed;
    }

    public boolean removeFooterView(View view) {
        boolean removed = footers.remove(view);
        rebuild();
        return removed;
    }

    public int getHeaderViewsCount() {
        return headers.size();
    }

    public int getFooterViewsCount() {
        return footers.size();
    }

    /** 구분선은 색 하나로만 그린다. */
    public void setDivider(Drawable divider) {
        if (divider == null) {
            dividerHeight = 0;
        } else if (divider instanceof ColorDrawable) {
            dividerColor = ((ColorDrawable) divider).getColor();
        }
        rebuild();
    }

    public void setDividerHeight(int height) {
        dividerHeight = height;
        rebuild();
    }

    public int getDividerHeight() {
        return dividerHeight;
    }

    public void setItemsCanFocus(boolean itemsCanFocus) {
    }
}
