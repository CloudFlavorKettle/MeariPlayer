/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.util.AttributeSet;
import java.util.Calendar;
import java.util.GregorianCalendar;

/** 날짜 고르기: 해·달·날을 숫자 고르는 상자 셋으로 고른다 (폰의 달력 모양은 없다). */
public class DatePicker extends FrameLayout {
    public interface OnDateChangedListener {
        void onDateChanged(DatePicker view, int year, int monthOfYear, int dayOfMonth);
    }

    private final NumberPicker year;
    private final NumberPicker month;
    private final NumberPicker day;
    private OnDateChangedListener listener;
    private long minDate = Long.MIN_VALUE;
    private long maxDate = Long.MAX_VALUE;

    public DatePicker(Context context) {
        this(context, null);
    }

    public DatePicker(Context context, AttributeSet attrs) {
        this(context, attrs, 0);
    }

    public DatePicker(Context context, AttributeSet attrs, int defStyleAttr) {
        super(context, attrs);
        LinearLayout row = new LinearLayout(context);
        row.setOrientation(LinearLayout.HORIZONTAL);
        year = new NumberPicker(context);
        year.setMinValue(1900);
        year.setMaxValue(2100);
        year.setWrapSelectorWheel(false);
        month = new NumberPicker(context);
        month.setMinValue(1);
        month.setMaxValue(12);
        day = new NumberPicker(context);
        day.setMinValue(1);
        day.setMaxValue(31);
        row.addView(year);
        row.addView(month);
        row.addView(day);
        addView(row, new FrameLayout.LayoutParams(-2, -2));
        NumberPicker.OnValueChangeListener changed = new NumberPicker.OnValueChangeListener() {
            public void onValueChange(NumberPicker picker, int oldVal, int newVal) {
                fitDays();
                if (listener != null) {
                    listener.onDateChanged(DatePicker.this, getYear(), getMonth(),
                            getDayOfMonth());
                }
            }
        };
        year.setOnValueChangedListener(changed);
        month.setOnValueChangedListener(changed);
        day.setOnValueChangedListener(changed);
        Calendar now = Calendar.getInstance();
        updateDate(now.get(Calendar.YEAR), now.get(Calendar.MONTH),
                now.get(Calendar.DAY_OF_MONTH));
    }

    /** 그 달의 날 수에 맞춘다. */
    private void fitDays() {
        int days = new GregorianCalendar(year.getValue(), month.getValue() - 1, 1)
                .getActualMaximum(Calendar.DAY_OF_MONTH);
        if (day.getValue() > days) {
            day.setValue(days);
        }
        day.setMaxValue(days);
    }

    public void init(int year, int monthOfYear, int dayOfMonth,
            OnDateChangedListener onDateChangedListener) {
        updateDate(year, monthOfYear, dayOfMonth);
        listener = onDateChangedListener;
    }

    public void setOnDateChangedListener(OnDateChangedListener onDateChangedListener) {
        listener = onDateChangedListener;
    }

    public void updateDate(int year, int month, int dayOfMonth) {
        this.year.setValue(year);
        this.month.setValue(month + 1);
        day.setMaxValue(31);
        day.setValue(dayOfMonth);
        fitDays();
    }

    public int getYear() {
        return year.getValue();
    }

    /** 달: 0이 1월이다. */
    public int getMonth() {
        return month.getValue() - 1;
    }

    public int getDayOfMonth() {
        return day.getValue();
    }

    public void setMinDate(long minDate) {
        this.minDate = minDate;
    }

    public long getMinDate() {
        return minDate;
    }

    public void setMaxDate(long maxDate) {
        this.maxDate = maxDate;
    }

    public long getMaxDate() {
        return maxDate;
    }

    public void setFirstDayOfWeek(int firstDayOfWeek) {
    }

    public int getFirstDayOfWeek() {
        return Calendar.SUNDAY;
    }

    public boolean getCalendarViewShown() {
        return false;
    }

    public void setCalendarViewShown(boolean shown) {
    }

    public boolean getSpinnersShown() {
        return true;
    }

    public void setSpinnersShown(boolean shown) {
    }
}
