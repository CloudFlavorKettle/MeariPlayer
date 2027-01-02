/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/**
 * 거꾸로 세는 타이머: 정한 간격마다 onTick을, 다 되면 onFinish를 메인 스레드에서 부른다.
 */
public abstract class CountDownTimer {
    private final long millisInFuture;
    private final long interval;
    private long stopAt;
    private boolean cancelled;
    private final Handler handler = new Handler();

    private final Runnable step = new Runnable() {
        @Override
        public void run() {
            if (cancelled) {
                return;
            }
            long left = stopAt - SystemClock.elapsedRealtime();
            if (left <= 0) {
                onFinish();
                return;
            }
            long started = SystemClock.elapsedRealtime();
            onTick(left);
            if (cancelled) {
                return;
            }
            // 폰에서처럼: 남은 시간이 한 간격보다 짧으면 끝날 때까지만 기다린다.
            long spent = SystemClock.elapsedRealtime() - started;
            long delay;
            if (left < interval) {
                delay = Math.max(0, left - spent);
            } else {
                delay = interval - spent;
                while (delay < 0) {
                    delay += interval;
                }
            }
            handler.postDelayed(this, delay);
        }
    };

    public CountDownTimer(long millisInFuture, long countDownInterval) {
        this.millisInFuture = millisInFuture;
        this.interval = Math.max(1, countDownInterval);
    }

    public final synchronized void cancel() {
        cancelled = true;
        handler.removeCallbacks(step);
    }

    public final synchronized CountDownTimer start() {
        cancelled = false;
        handler.removeCallbacks(step);
        if (millisInFuture <= 0) {
            onFinish();
            return this;
        }
        stopAt = SystemClock.elapsedRealtime() + millisInFuture;
        handler.post(step);
        return this;
    }

    public abstract void onTick(long millisUntilFinished);

    public abstract void onFinish();
}
