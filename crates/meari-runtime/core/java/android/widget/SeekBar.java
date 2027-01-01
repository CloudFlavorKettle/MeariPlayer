/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.util.AttributeSet;
import android.view.MotionEvent;
import dev.meari.android.Host;

/** 손잡이를 끌어 값을 고르는 막대. */
public class SeekBar extends AbsSeekBar {
    public interface OnSeekBarChangeListener {
        void onProgressChanged(SeekBar seekBar, int progress, boolean fromUser);

        void onStartTrackingTouch(SeekBar seekBar);

        void onStopTrackingTouch(SeekBar seekBar);
    }

    private OnSeekBarChangeListener listener;

    public SeekBar(Context context) {
        super(context);
        setIndeterminate(false);
    }

    public SeekBar(Context context, AttributeSet attrs) {
        super(context, attrs);
        setIndeterminate(false);
    }

    public SeekBar(Context context, AttributeSet attrs, int defStyle) {
        this(context, attrs);
    }

    @Override
    void size() {
        setMinimumHeight(36);
        setMinimumWidth(96);
    }

    public void setOnSeekBarChangeListener(OnSeekBarChangeListener listener) {
        this.listener = listener;
    }

    @Override
    void onProgressChanged(boolean fromUser) {
        if (listener != null) {
            listener.onProgressChanged(this, getProgress(), fromUser);
        }
    }

    @Override
    float trackLeft() {
        return 14;
    }

    @Override
    float trackRight() {
        return getWidth() - 14;
    }

    @Override
    public boolean onTouchEvent(MotionEvent event) {
        if (!isEnabled()) {
            return false;
        }
        int action = event.getAction();
        if (action == MotionEvent.ACTION_DOWN && listener != null) {
            listener.onStartTrackingTouch(this);
        }
        if (action == MotionEvent.ACTION_DOWN || action == MotionEvent.ACTION_MOVE
                || action == MotionEvent.ACTION_UP) {
            float span = trackRight() - trackLeft();
            float at = span <= 0 ? 0 : (event.getX() - trackLeft()) / span;
            at = Math.max(0, Math.min(1, at));
            setProgressFromUser(Math.round(at * getMax()));
        }
        if ((action == MotionEvent.ACTION_UP || action == MotionEvent.ACTION_CANCEL)
                && listener != null) {
            listener.onStopTrackingTouch(this);
        }
        return true;
    }

    @Override
    protected void onDraw(Canvas canvas) {
        super.onDraw(canvas);
        Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
        paint.setColor(isEnabled() ? Host.accentColor() : Host.dimTextColor());
        float x = trackLeft() + (trackRight() - trackLeft()) * fraction();
        canvas.drawCircle(x, getHeight() / 2f, 9, paint);
    }
}
