/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.content.Context;
import android.content.DialogInterface;
import android.widget.TimePicker;

/** 시각을 고르는 대화 상자. */
public class TimePickerDialog extends AlertDialog implements DialogInterface.OnClickListener,
        TimePicker.OnTimeChangedListener {
    public interface OnTimeSetListener {
        void onTimeSet(TimePicker view, int hourOfDay, int minute);
    }

    private final TimePicker picker;
    private final OnTimeSetListener listener;

    public TimePickerDialog(Context context, OnTimeSetListener listener, int hourOfDay,
            int minute, boolean is24HourView) {
        this(context, 0, listener, hourOfDay, minute, is24HourView);
    }

    public TimePickerDialog(Context context, int themeResId, OnTimeSetListener listener,
            int hourOfDay, int minute, boolean is24HourView) {
        super(context, themeResId);
        this.listener = listener;
        picker = new TimePicker(context);
        picker.setIs24HourView(Boolean.valueOf(is24HourView));
        picker.setHour(hourOfDay);
        picker.setMinute(minute);
        setView(picker);
        setButton(BUTTON_POSITIVE, context.getString(android.R.string.ok), this);
        setButton(BUTTON_NEGATIVE, context.getString(android.R.string.cancel), this);
    }

    public void onClick(DialogInterface dialog, int which) {
        if (which == BUTTON_POSITIVE && listener != null) {
            listener.onTimeSet(picker, picker.getHour(), picker.getMinute());
        }
    }

    public void onTimeChanged(TimePicker view, int hourOfDay, int minute) {
    }

    public void updateTime(int hourOfDay, int minuteOfHour) {
        picker.setHour(hourOfDay);
        picker.setMinute(minuteOfHour);
    }
}
