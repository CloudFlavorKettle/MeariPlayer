/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.app.AlertDialog;
import android.content.Context;
import android.content.DialogInterface;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Path;
import android.util.AttributeSet;
import dev.meari.android.Host;

/** 누르면 항목들이 대화 상자로 펼쳐지고, 그 가운데 하나를 고르는 뷰. */
public class Spinner extends AbsSpinner {
    public static final int MODE_DIALOG = 0;
    public static final int MODE_DROPDOWN = 1;

    private CharSequence prompt;
    private final Context context;

    public Spinner(Context context) {
        super(context);
        this.context = context;
        look();
    }

    public Spinner(Context context, int mode) {
        this(context);
    }

    public Spinner(Context context, AttributeSet attrs) {
        super(context, attrs);
        this.context = context;
        prompt = Host.attr(attrs, "prompt");
        look();
    }

    public Spinner(Context context, AttributeSet attrs, int defStyle) {
        this(context, attrs);
    }

    private void look() {
        setPadding(0, 0, 28, 0);
        setMinimumHeight(40);
    }

    public void setPrompt(CharSequence prompt) {
        this.prompt = prompt;
    }

    public CharSequence getPrompt() {
        return prompt;
    }

    @Override
    void refresh() {
        super.refresh();
        // 처음 항목이 정해질 때도 폰에서처럼 알린다.
        if (adapter != null && selected >= 0 && onItemSelectedListener != null) {
            onItemSelectedListener.onItemSelected(this, getSelectedView(), selected,
                    adapter.getItemId(selected));
        }
    }

    @Override
    public void setOnItemSelectedListener(OnItemSelectedListener listener) {
        super.setOnItemSelectedListener(listener);
        if (listener != null && adapter != null && selected >= 0) {
            listener.onItemSelected(this, getSelectedView(), selected,
                    adapter.getItemId(selected));
        }
    }

    @Override
    public boolean performClick() {
        if (adapter == null || adapter.getCount() == 0) {
            return true;
        }
        CharSequence[] names = new CharSequence[adapter.getCount()];
        for (int i = 0; i < names.length; i++) {
            Object item = adapter.getItem(i);
            names[i] = item instanceof CharSequence ? (CharSequence) item : String.valueOf(item);
        }
        AlertDialog.Builder builder = new AlertDialog.Builder(context);
        if (prompt != null) {
            builder.setTitle(prompt);
        }
        builder.setSingleChoiceItems(names, selected, new DialogInterface.OnClickListener() {
            public void onClick(DialogInterface dialog, int which) {
                dialog.dismiss();
                select(which, true);
            }
        });
        builder.show();
        return true;
    }

    @Override
    protected void onDraw(Canvas canvas) {
        Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        paint.setColor(Host.dimTextColor());
        float x = getWidth() - 20;
        float y = getHeight() / 2f - 3;
        Path arrow = new Path();
        arrow.moveTo(x, y);
        arrow.lineTo(x + 12, y);
        arrow.lineTo(x + 6, y + 7);
        arrow.close();
        canvas.drawPath(arrow, paint);
        paint.setColor(Host.dividerColor());
        canvas.drawRect(0, getHeight() - 1, getWidth(), getHeight(), paint);
    }
}
