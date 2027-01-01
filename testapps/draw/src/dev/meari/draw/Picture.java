package dev.meari.draw;

import android.content.Context;
import android.graphics.Bitmap;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.RectF;
import android.util.AttributeSet;
import android.view.View;

/**
 * 자기 모습을 직접 그리는 뷰. 그리기 기능을 하나씩 정해진 자리에 그려 두어, 테스트가 그
 * 자리의 점 색을 확인한다.
 */
public class Picture extends View {
    static final int BACKGROUND = 0xFF102030;

    private final Paint paint = new Paint();
    private int sizeChanges;

    public Picture(Context context, AttributeSet attrs) {
        super(context, attrs);
    }

    @Override
    protected void onSizeChanged(int w, int h, int oldw, int oldh) {
        sizeChanges++;
    }

    private Paint fill(int color, boolean smooth) {
        paint.setStyle(Paint.Style.FILL);
        paint.setColor(color);
        paint.setAntiAlias(smooth);
        return paint;
    }

    @Override
    protected void onDraw(Canvas canvas) {
        canvas.drawColor(BACKGROUND);

        // 사각형, 그리고 그 위에 겹친 비치는 사각형.
        canvas.drawRect(10, 10, 60, 60, fill(0xFFFF0000, false));
        canvas.drawRect(new RectF(40, 40, 90, 90), fill(0x8000FF00, false));

        // 원.
        canvas.drawCircle(130, 40, 30, fill(0xFF0000FF, true));

        // 고리: 바깥 원과 반대 방향으로 감은 안쪽 원.
        Path ring = new Path();
        ring.addCircle(210, 40, 30, Path.Direction.CW);
        ring.addCircle(210, 40, 15, Path.Direction.CCW);
        canvas.drawPath(ring, fill(0xFFFFFF00, true));

        // 테두리만 그린 사각형.
        Paint stroke = new Paint();
        stroke.setStyle(Paint.Style.STROKE);
        stroke.setStrokeWidth(6);
        stroke.setColor(0xFFFFFFFF);
        canvas.drawRect(260, 10, 320, 70, stroke);

        // 굵은 선.
        Paint pen = new Paint(Paint.ANTI_ALIAS_FLAG);
        pen.setStrokeWidth(4);
        pen.setARGB(255, 255, 0, 255);
        canvas.drawLine(340, 10, 400, 70, pen);

        // 옮기고 두 배로 키워서 그리기. 되돌린 뒤에는 영향이 없어야 한다.
        int saved = canvas.save();
        canvas.translate(420, 10);
        canvas.scale(2, 2);
        canvas.drawRect(0, 0, 20, 20, fill(0xFF00FFFF, false));
        canvas.restoreToCount(saved);

        // 그릴 범위를 좁힌 채 전체를 칠하기.
        canvas.save();
        canvas.clipRect(10, 80, 60, 110);
        canvas.drawColor(0xFFFFFFFF);
        canvas.restore();

        // 따로 만든 그림에 그린 뒤, 그대로 한 번, 두 배로 늘여 한 번 올리기.
        Bitmap stamp = Bitmap.createBitmap(20, 20, Bitmap.Config.ARGB_8888);
        Canvas onStamp = new Canvas(stamp);
        onStamp.drawColor(0xFFFF0000);
        onStamp.drawCircle(10, 10, 8, fill(0xFFFFFFFF, false));
        canvas.drawBitmap(stamp, 100, 85, null);
        canvas.drawBitmap(stamp, null, new RectF(140, 78, 180, 118), null);

        // 글자.
        Paint label = new Paint();
        label.setColor(0xFFFFFFFF);
        label.setTextSize(16);
        canvas.drawText("그림 " + getWidth() + "x" + getHeight() + ", 크기 알림 " + sizeChanges
                + "번, 점 " + Integer.toHexString(stamp.getPixel(10, 10)), 200, 110, label);
    }
}
