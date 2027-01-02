/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.graphics.Canvas;
import android.util.AttributeSet;
import dev.meari.android.Host;

/** 켜짐·꺼짐 두 상태를 갖는 버튼 (체크박스, 라디오 버튼, 스위치 등). */
public abstract class CompoundButton extends Button implements Checkable {
    public interface OnCheckedChangeListener {
        void onCheckedChanged(CompoundButton buttonView, boolean isChecked);
    }

    private boolean checked;
    private boolean broadcasting;
    private OnCheckedChangeListener listener;
    /** 라디오 묶음이 쓰는 알림. */
    OnCheckedChangeListener groupListener;

    public CompoundButton(Context context) {
        super(context);
        plain();
    }

    public CompoundButton(Context context, AttributeSet attrs) {
        super(context, attrs);
        plain();
        checked = "true".equals(Host.attr(attrs, "checked"));
    }

    public CompoundButton(Context context, AttributeSet attrs, int defStyle) {
        this(context, attrs);
    }

    /** 버튼의 회색 바탕 없이, 표시를 그릴 자리를 왼쪽에 비워 둔다. */
    void plain() {
        if (getBackground() == null) {
            setBackgroundColor(0);
        }
        setGravity(0x13);
        // 화면 XML에 여백을 적었으면 그것을, 아니면 기본 여백을 쓴다.
        int left = getPaddingLeft();
        int top = getPaddingTop();
        int right = getPaddingRight();
        int bottom = getPaddingBottom();
        if (left == 0 && top == 0 && right == 0 && bottom == 0) {
            left = 6;
            top = 8;
            right = 8;
            bottom = 8;
        }
        setPadding(left, top, right, bottom);
    }

    /** 앱이 정한 왼쪽 여백 (표시는 그 바로 오른쪽에 그린다). */
    int markLeft;

    /**
     * 표시가 설 자리를 글자 왼쪽에 더 비운다 (폰에서도 표시의 너비가 여백에 더해진다). 그래서
     * getPaddingLeft()는 앱이 준 값보다 표시의 자리만큼 크다.
     */
    @Override
    public void setPadding(int left, int top, int right, int bottom) {
        markLeft = left;
        int mark = markWidth();
        super.setPadding(mark == 0 ? left : left + mark + 8, top, right, bottom);
    }

    /** 표시(네모, 동그라미, 스위치)의 너비. */
    int markWidth() {
        return 20;
    }

    public void toggle() {
        setChecked(!checked);
    }

    @Override
    public boolean performClick() {
        toggle();
        return super.performClick() || true;
    }

    public boolean isChecked() {
        return checked;
    }

    public void setChecked(boolean checked) {
        if (this.checked == checked) {
            return;
        }
        this.checked = checked;
        invalidate();
        // 알림을 받은 쪽이 다시 setChecked를 불러도 끝없이 돌지 않게 한다.
        if (broadcasting) {
            return;
        }
        broadcasting = true;
        if (listener != null) {
            listener.onCheckedChanged(this, checked);
        }
        if (groupListener != null) {
            groupListener.onCheckedChanged(this, checked);
        }
        broadcasting = false;
    }

    public void setOnCheckedChangeListener(OnCheckedChangeListener listener) {
        this.listener = listener;
    }

    /** 표시의 색 바꾸기: 받기만 한다 (메아리의 표시는 테마의 색으로 그린다). */
    public void setButtonTintList(android.content.res.ColorStateList tint) {
        dev.meari.android.Host.notice("CompoundButton.setButtonTintList");
    }

    public android.content.res.ColorStateList getButtonTintList() {
        return null;
    }

    public void setButtonTintMode(android.graphics.PorterDuff.Mode tintMode) {
    }

    public android.graphics.PorterDuff.Mode getButtonTintMode() {
        return null;
    }

    public void setButtonDrawable(int resource) {
    }

    public void setButtonDrawable(android.graphics.drawable.Drawable drawable) {
    }

    /** 표시를 그린다. */
    void drawMark(Canvas canvas, float left, float top, float size) {
        Host.drawMark(canvas, left, top, size, checked, false, isEnabled());
    }

    @Override
    protected void onDraw(Canvas canvas) {
        float size = 20;
        drawMark(canvas, markLeft, (getHeight() - size) / 2f, size);
    }

    /** 표시의 그림: 표시는 메아리가 직접 그려서 내줄 그림이 없다. */
    public android.graphics.drawable.Drawable getButtonDrawable() {
        return null;
    }
}
