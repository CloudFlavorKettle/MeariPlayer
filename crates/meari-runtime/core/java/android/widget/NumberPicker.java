/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.util.AttributeSet;
import android.view.Gravity;
import android.view.View;

/**
 * 숫자를 고르는 뷰. 폰에서는 바퀴처럼 돌리지만, 메아리에서는 위·아래 단추 사이에 지금 값을
 * 보여 준다 (▲ 값 ▼). 단추를 누르면 하나씩 바뀐다.
 */
public class NumberPicker extends LinearLayout {
    public interface OnValueChangeListener {
        void onValueChange(NumberPicker picker, int oldVal, int newVal);
    }

    public interface Formatter {
        String format(int value);
    }

    public interface OnScrollListener {
        int SCROLL_STATE_IDLE = 0;
        int SCROLL_STATE_TOUCH_SCROLL = 1;
        int SCROLL_STATE_FLING = 2;

        void onScrollStateChange(NumberPicker view, int scrollState);
    }

    private int min;
    private int max;
    private int value;
    private boolean wrap = true;
    private boolean wrapChosen;
    private String[] displayed;
    private Formatter formatter;
    private OnValueChangeListener listener;
    private Button up;
    private Button down;
    private TextView shown;

    public NumberPicker(Context context) {
        super(context);
        build(context);
    }

    public NumberPicker(Context context, AttributeSet attrs) {
        super(context, attrs);
        build(context);
    }

    public NumberPicker(Context context, AttributeSet attrs, int defStyle) {
        super(context, attrs);
        build(context);
    }

    private void build(Context context) {
        setOrientation(VERTICAL);
        setGravity(Gravity.CENTER_HORIZONTAL);
        up = new Button(context);
        up.setText("\u25B2");
        down = new Button(context);
        down.setText("\u25BC");
        shown = new TextView(context);
        shown.setGravity(Gravity.CENTER);
        shown.setPadding(8, 8, 8, 8);
        shown.setTextSize(18);
        addView(up, new LayoutParams(64, LayoutParams.WRAP_CONTENT));
        addView(shown, new LayoutParams(64, LayoutParams.WRAP_CONTENT));
        addView(down, new LayoutParams(64, LayoutParams.WRAP_CONTENT));
        up.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                step(1);
            }
        });
        down.setOnClickListener(new View.OnClickListener() {
            @Override
            public void onClick(View v) {
                step(-1);
            }
        });
        show();
    }

    private boolean wraps() {
        // 폰에서처럼: 따로 정하지 않았으면 값이 넷 이상일 때 끝에서 처음으로 돈다.
        return wrapChosen ? wrap : max - min >= 3;
    }

    private void step(int by) {
        if (!isEnabled()) {
            return;
        }
        int next = value + by;
        if (next > max) {
            next = wraps() ? min : max;
        } else if (next < min) {
            next = wraps() ? max : min;
        }
        change(next, true);
    }

    private void change(int next, boolean tell) {
        if (next == value) {
            return;
        }
        int old = value;
        value = next;
        show();
        if (tell && listener != null) {
            listener.onValueChange(this, old, value);
        }
    }

    private void show() {
        String text;
        if (displayed != null && value - min >= 0 && value - min < displayed.length) {
            text = displayed[value - min];
        } else if (formatter != null) {
            text = formatter.format(value);
        } else {
            text = Integer.toString(value);
        }
        shown.setText(text);
    }

    public void setOnValueChangedListener(OnValueChangeListener onValueChangedListener) {
        listener = onValueChangedListener;
    }

    public void setOnScrollListener(OnScrollListener onScrollListener) {
    }

    public void setFormatter(Formatter formatter) {
        this.formatter = formatter;
        show();
    }

    public int getValue() {
        return value;
    }

    public void setValue(int value) {
        change(Math.max(min, Math.min(max, value)), false);
    }

    public int getMinValue() {
        return min;
    }

    public void setMinValue(int minValue) {
        if (minValue < 0) {
            throw new IllegalArgumentException("minValue must be >= 0");
        }
        min = minValue;
        if (value < min) {
            value = min;
        }
        show();
    }

    public int getMaxValue() {
        return max;
    }

    public void setMaxValue(int maxValue) {
        if (maxValue < 0) {
            throw new IllegalArgumentException("maxValue must be >= 0");
        }
        max = maxValue;
        if (value > max) {
            value = max;
        }
        show();
    }

    public String[] getDisplayedValues() {
        return displayed;
    }

    public void setDisplayedValues(String[] displayedValues) {
        displayed = displayedValues;
        show();
    }

    public boolean getWrapSelectorWheel() {
        return wraps();
    }

    public void setWrapSelectorWheel(boolean wrapSelectorWheel) {
        wrap = wrapSelectorWheel;
        wrapChosen = true;
    }

    public void setOnLongPressUpdateInterval(long intervalMillis) {
    }

    @Override
    public void setEnabled(boolean enabled) {
        super.setEnabled(enabled);
        up.setEnabled(enabled);
        down.setEnabled(enabled);
    }
}
