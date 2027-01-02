/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.content.Context;
import android.content.DialogInterface;
import android.widget.DatePicker;

/** 날짜를 고르는 대화 상자. */
public class DatePickerDialog extends AlertDialog implements DialogInterface.OnClickListener,
        DatePicker.OnDateChangedListener {
    public interface OnDateSetListener {
        void onDateSet(DatePicker view, int year, int month, int dayOfMonth);
    }

    private final DatePicker picker;
    private OnDateSetListener listener;

    public DatePickerDialog(Context context, OnDateSetListener listener, int year, int month,
            int dayOfMonth) {
        this(context, 0, listener, year, month, dayOfMonth);
    }

    public DatePickerDialog(Context context, int themeResId, OnDateSetListener listener,
            int year, int monthOfYear, int dayOfMonth) {
        super(context, themeResId);
        this.listener = listener;
        picker = new DatePicker(context);
        picker.init(year, monthOfYear, dayOfMonth, this);
        setView(picker);
        setButton(BUTTON_POSITIVE, context.getString(android.R.string.ok), this);
        setButton(BUTTON_NEGATIVE, context.getString(android.R.string.cancel), this);
    }

    public void setOnDateSetListener(OnDateSetListener listener) {
        this.listener = listener;
    }

    public void onClick(DialogInterface dialog, int which) {
        if (which == BUTTON_POSITIVE && listener != null) {
            listener.onDateSet(picker, picker.getYear(), picker.getMonth(),
                    picker.getDayOfMonth());
        }
    }

    public void onDateChanged(DatePicker view, int year, int month, int dayOfMonth) {
    }

    public DatePicker getDatePicker() {
        return picker;
    }

    public void updateDate(int year, int month, int dayOfMonth) {
        picker.updateDate(year, month, dayOfMonth);
    }
}
