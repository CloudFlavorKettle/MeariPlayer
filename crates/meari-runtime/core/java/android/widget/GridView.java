/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.util.AttributeSet;
import android.view.Gravity;
import android.view.View;
import dev.meari.android.Host;

/**
 * 항목을 여러 칸으로 늘어놓고 세로로 밀어 보는 격자. 칸의 너비는 모두 같고(남는 자리를 똑같이
 * 나눈다), 줄의 높이는 그 줄에서 가장 큰 항목을 따른다.
 */
public class GridView extends AbsListView {
    public static final int AUTO_FIT = -1;
    public static final int NO_STRETCH = 0;
    public static final int STRETCH_SPACING = 1;
    public static final int STRETCH_COLUMN_WIDTH = 2;
    public static final int STRETCH_SPACING_UNIFORM = 3;

    private int numColumns = 1;
    private int columnWidth;
    private int horizontalSpacing;
    private int verticalSpacing;
    private int stretchMode = STRETCH_COLUMN_WIDTH;
    private int gravity = Gravity.LEFT;
    /** 칸 수를 너비에 맞춰 정했을 때, 그때의 너비. */
    private int fittedWidth = -1;

    public GridView(Context context) {
        super(context);
        dividerHeight = 0;
    }

    public GridView(Context context, AttributeSet attrs) {
        super(context, attrs);
        dividerHeight = 0;
        String columns = Host.attr(attrs, "numColumns");
        if (columns != null) {
            numColumns = (int) Float.parseFloat(columns);
        }
        columnWidth = size(attrs, "columnWidth");
        horizontalSpacing = size(attrs, "horizontalSpacing");
        verticalSpacing = size(attrs, "verticalSpacing");
        String stretch = Host.attr(attrs, "stretchMode");
        if (stretch != null) {
            stretchMode = (int) Float.parseFloat(stretch);
        }
    }

    public GridView(Context context, AttributeSet attrs, int defStyle) {
        this(context, attrs);
    }

    private static int size(AttributeSet attrs, String name) {
        String value = Host.attr(attrs, name);
        return value == null ? 0 : (int) Float.parseFloat(value);
    }

    /** 한 줄의 칸 수. "너비에 맞추기"이면 지금 너비(아직 모르면 창의 너비)에 들어가는 만큼. */
    private int columns() {
        if (numColumns > 0) {
            return numColumns;
        }
        int width = getWidth() > 0 ? getWidth() : Host.windowWidth();
        fittedWidth = getWidth();
        if (columnWidth <= 0) {
            return 2;
        }
        int fit = (width + horizontalSpacing) / (columnWidth + horizontalSpacing);
        return Math.max(1, fit);
    }

    @Override
    void arrange() {
        int columns = columns();
        int count = items.size();
        for (int first = 0; first < count; first += columns) {
            if (first > 0 && verticalSpacing > 0) {
                View gap = new View(context());
                Host.layout(gap, -1, verticalSpacing, 0, 0);
                rows.addView(gap);
            }
            LinearLayout row = new LinearLayout(context());
            row.setOrientation(LinearLayout.HORIZONTAL);
            Host.layout(row, -1, -2, 0, 0);
            for (int column = 0; column < columns; column++) {
                if (column > 0 && horizontalSpacing > 0) {
                    View gap = new View(context());
                    Host.layout(gap, horizontalSpacing, 1, 0, 0);
                    row.addView(gap);
                }
                int position = first + column;
                // 마지막 줄의 빈칸도 자리를 차지해야 칸의 너비가 다른 줄과 같다.
                View cell = position < count ? frame(position) : new View(context());
                Host.layout(cell, 0, position < count ? -2 : 1, 1, 0);
                row.addView(cell);
            }
            rows.addView(row);
        }
    }

    @Override
    protected void onSizeChanged(int w, int h, int oldw, int oldh) {
        super.onSizeChanged(w, h, oldw, oldh);
        // 너비에 맞춰 칸 수를 정하는 격자는 너비를 알게 되면 다시 늘어놓는다.
        if (numColumns <= 0 && w != fittedWidth && adapter != null) {
            post(new Runnable() {
                public void run() {
                    rebuild();
                }
            });
        }
    }

    public void setNumColumns(int numColumns) {
        this.numColumns = numColumns;
        rebuild();
    }

    public int getNumColumns() {
        return columns();
    }

    public void setColumnWidth(int columnWidth) {
        this.columnWidth = columnWidth;
        rebuild();
    }

    public int getColumnWidth() {
        return columnWidth;
    }

    public int getRequestedColumnWidth() {
        return columnWidth;
    }

    public void setHorizontalSpacing(int horizontalSpacing) {
        this.horizontalSpacing = horizontalSpacing;
        rebuild();
    }

    public int getHorizontalSpacing() {
        return horizontalSpacing;
    }

    public int getRequestedHorizontalSpacing() {
        return horizontalSpacing;
    }

    public void setVerticalSpacing(int verticalSpacing) {
        this.verticalSpacing = verticalSpacing;
        rebuild();
    }

    public int getVerticalSpacing() {
        return verticalSpacing;
    }

    /** 남는 자리는 언제나 칸들이 똑같이 나눠 갖는다. 다른 방식은 기억만 한다. */
    public void setStretchMode(int stretchMode) {
        this.stretchMode = stretchMode;
    }

    public int getStretchMode() {
        return stretchMode;
    }

    public void setGravity(int gravity) {
        this.gravity = gravity;
    }

    public int getGravity() {
        return gravity;
    }
}
