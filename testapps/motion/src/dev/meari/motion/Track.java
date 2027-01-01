package dev.meari.motion;

import android.content.Context;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.os.Handler;
import android.os.Message;
import android.util.AttributeSet;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.SurfaceHolder;
import android.view.SurfaceView;

/**
 * 게임처럼 스스로 움직이는 뷰. 따로 도는 스레드가 20밀리초마다 공을 옮기고 장면을 그린다.
 * 벽에서 튕길 때마다 화면(Activity)의 Handler에게 쪽지를 보낸다.
 * 누르거나 끌면 공이 그 자리로 가고, 왼쪽·오른쪽 방향키로 굴러가는 쪽이 바뀐다.
 */
public class Track extends SurfaceView implements SurfaceHolder.Callback {
    static final int BACKGROUND = 0xFF202020;
    static final int BALL = 0xFFFFCC00;
    static final int RADIUS = 10;
    /** 한 장면에 공이 움직이는 거리. */
    static final int STEP = 2;
    static final int FRAME_MILLIS = 20;
    static final int BOUNCED = 1;

    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Object lock = new Object();
    private Handler handler;
    private Thread thread;
    private volatile boolean running;
    private boolean ready;
    private int x = RADIUS;
    private int y = -1;
    private int direction = 1;
    private int bounces;

    public Track(Context context, AttributeSet attrs) {
        super(context, attrs);
        getHolder().addCallback(this);
        setFocusable(true);
    }

    void setHandler(Handler handler) {
        this.handler = handler;
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
        synchronized (lock) {
            ready = true;
        }
    }

    @Override
    public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
        synchronized (lock) {
            ready = false;
        }
    }

    /** 스레드를 시작한다. 이미 돌고 있으면 그대로 둔다. */
    void start() {
        if (running) {
            return;
        }
        running = true;
        thread = new Thread("track") {
            @Override
            public void run() {
                loop();
            }
        };
        thread.start();
    }

    /** 스레드를 멈추고 끝날 때까지 기다린다. */
    void stop() {
        if (!running) {
            return;
        }
        running = false;
        try {
            thread.join();
        } catch (InterruptedException e) {
            Thread.currentThread().interrupt();
        }
    }

    boolean isRunning() {
        return thread != null && thread.isAlive();
    }

    private void loop() {
        while (running) {
            boolean bounced = false;
            synchronized (lock) {
                if (ready) {
                    bounced = move();
                    drawScene();
                }
            }
            if (bounced && handler != null) {
                Message message = handler.obtainMessage(BOUNCED);
                message.arg1 = bounces;
                handler.sendMessage(message);
            }
            try {
                Thread.sleep(FRAME_MILLIS);
            } catch (InterruptedException e) {
                return;
            }
        }
    }

    /** 공을 한 걸음 옮긴다. 벽에서 튕겼으면 true. */
    private boolean move() {
        if (y < 0) {
            y = getHeight() / 2;
        }
        x += STEP * direction;
        if (x > getWidth() - RADIUS) {
            x = getWidth() - RADIUS;
        } else if (x < RADIUS) {
            x = RADIUS;
        } else {
            return false;
        }
        direction = -direction;
        bounces++;
        return true;
    }

    private void drawScene() {
        Canvas canvas = getHolder().lockCanvas();
        if (canvas == null) {
            return;
        }
        canvas.drawColor(BACKGROUND);
        paint.setColor(BALL);
        canvas.drawCircle(x, y, RADIUS, paint);
        getHolder().unlockCanvasAndPost(canvas);
    }

    @Override
    public boolean onTouchEvent(MotionEvent event) {
        synchronized (lock) {
            x = Math.max(RADIUS, Math.min(getWidth() - RADIUS, (int) event.getX()));
            y = Math.max(RADIUS, Math.min(getHeight() - RADIUS, (int) event.getY()));
        }
        return true;
    }

    @Override
    public boolean onKeyDown(int keyCode, KeyEvent event) {
        synchronized (lock) {
            if (keyCode == KeyEvent.KEYCODE_DPAD_LEFT) {
                direction = -1;
                return true;
            }
            if (keyCode == KeyEvent.KEYCODE_DPAD_RIGHT) {
                direction = 1;
                return true;
            }
        }
        return super.onKeyDown(keyCode, event);
    }
}
