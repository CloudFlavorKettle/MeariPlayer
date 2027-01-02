/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.util.AttributeSet;
import java.util.Calendar;

/** 시각 고르기: 시와 분을 숫자 고르는 상자 둘로 고른다. 언제나 24시간으로 보인다. */
public class TimePicker extends FrameLayout {
    public interface OnTimeChangedListener {
        void onTimeChanged(TimePicker view, int hourOfDay, int minute);
    }

    private final NumberPicker hour;
    private final NumberPicker minute;
    private OnTimeChangedListener listener;
    private boolean is24Hour = true;

    public TimePicker(Context context) {
        this(context, null);
    }

    public TimePicker(Context context, AttributeSet attrs) {
        this(context, attrs, 0);
    }

    public TimePicker(Context context, AttributeSet attrs, int defStyleAttr) {
        super(context, attrs);
        LinearLayout row = new LinearLayout(context);
        row.setOrientation(LinearLayout.HORIZONTAL);
        hour = new NumberPicker(context);
        hour.setMinValue(0);
        hour.setMaxValue(23);
        minute = new NumberPicker(context);
        minute.setMinValue(0);
        minute.setMaxValue(59);
        row.addView(hour);
        row.addView(minute);
        addView(row, new FrameLayout.LayoutParams(-2, -2));
        NumberPicker.OnValueChangeListener changed = new NumberPicker.OnValueChangeListener() {
            public void onValueChange(NumberPicker picker, int oldVal, int newVal) {
                if (listener != null) {
                    listener.onTimeChanged(TimePicker.this, getHour(), getMinute());
                }
            }
        };
        hour.setOnValueChangedListener(changed);
        minute.setOnValueChangedListener(changed);
        Calendar now = Calendar.getInstance();
        hour.setValue(now.get(Calendar.HOUR_OF_DAY));
        minute.setValue(now.get(Calendar.MINUTE));
    }

    public void setHour(int hour) {
        this.hour.setValue(hour);
    }

    public int getHour() {
        return hour.getValue();
    }

    public void setMinute(int minute) {
        this.minute.setValue(minute);
    }

    public int getMinute() {
        return minute.getValue();
    }

    public void setCurrentHour(Integer currentHour) {
        setHour(currentHour.intValue());
    }

    public Integer getCurrentHour() {
        return Integer.valueOf(getHour());
    }

    public void setCurrentMinute(Integer currentMinute) {
        setMinute(currentMinute.intValue());
    }

    public Integer getCurrentMinute() {
        return Integer.valueOf(getMinute());
    }

    public void setIs24HourView(Boolean is24HourView) {
        is24Hour = is24HourView == null || is24HourView.booleanValue();
    }

    public boolean is24HourView() {
        return is24Hour;
    }

    public void setOnTimeChangedListener(OnTimeChangedListener onTimeChangedListener) {
        listener = onTimeChangedListener;
    }
}
