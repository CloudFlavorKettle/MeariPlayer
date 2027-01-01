package dev.meari.draw;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.util.AttributeSet;
import android.view.SurfaceHolder;
import android.view.SurfaceView;

/**
 * 게임처럼 그리는 뷰: 그릴 곳이 생기면 Canvas를 빌려 한 장면을 그리고 돌려준다.
 * advance()를 부를 때마다 공이 오른쪽으로 옮겨진 새 장면을 그린다.
 */
public class Stage extends SurfaceView implements SurfaceHolder.Callback {
    static final int BACKGROUND = 0xFF003300;

    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final boolean refusedEarly;
    private int step;
    private int created;
    private int changed;

    public Stage(Context context, AttributeSet attrs) {
        super(context, attrs);
        getHolder().addCallback(this);
        // 그릴 곳이 생기기 전에는 Canvas를 빌릴 수 없다.
        refusedEarly = getHolder().lockCanvas() == null;
        paint.setTextSize(14);
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
        created++;
    }

    @Override
    public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
        changed++;
        drawScene();
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
    }

    void advance() {
        step++;
        drawScene();
    }

    private void drawScene() {
        SurfaceHolder holder = getHolder();
        Canvas canvas = holder.lockCanvas();
        if (canvas == null) {
            return;
        }
        // 빌려 간 동안에는 또 빌릴 수 없다.
        boolean refusedTwice = holder.lockCanvas() == null;
        canvas.drawColor(BACKGROUND);
        paint.setColor(0xFFFFFFFF);
        canvas.drawCircle(30 + step * 40, getHeight() / 2, 12, paint);
        canvas.drawText("공 " + step + ", 생김 " + created + ", 바뀜 " + changed, 10, 20, paint);
        canvas.drawText((refusedEarly ? "먼저 빌리기 거절" : "먼저 빌려짐") + ", "
                + (refusedTwice ? "겹쳐 빌리기 거절" : "겹쳐 빌려짐"), 10, 40, paint);
        holder.unlockCanvasAndPost(canvas);
    }
}
