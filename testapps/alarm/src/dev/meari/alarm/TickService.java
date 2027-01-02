package dev.meari.alarm;

import android.app.Notification;
import android.app.Service;
import android.content.Intent;
import android.os.Binder;
import android.os.Handler;
import android.os.IBinder;

/**
 * 화면 없이 도는 서비스: 1초마다 방송을 보내고, 하는 동안 알림을 띄워 두며, 정한 횟수를
 * 채우면 스스로 끝난다.
 */
public class TickService extends Service {
    class Local extends Binder {
        TickService service() {
            return TickService.this;
        }
    }

    static int createdCount;
    int created;
    private final Handler handler = new Handler();
    private int left;
    private int sent;

    private final Runnable tick = new Runnable() {
        public void run() {
            sent++;
            sendBroadcast(new Intent(MainActivity.ACTION_TICK).putExtra("n", sent));
            startForeground(3, progress());
            if (--left > 0) {
                handler.postDelayed(this, 1000);
            } else {
                stopSelf();
            }
        }
    };

    private Notification progress() {
        return new Notification.Builder(this)
                .setContentTitle("세는 중")
                .setContentText(sent + "번 보냄")
                .setOngoing(true)
                .build();
    }

    @Override
    public void onCreate() {
        created = ++createdCount;
        MainActivity.note("만듦" + created);
    }

    @Override
    public int onStartCommand(Intent intent, int flags, int startId) {
        left = intent.getIntExtra("times", 1);
        MainActivity.note("명령" + startId + ":" + left);
        startForeground(3, progress());
        handler.removeCallbacks(tick);
        handler.postDelayed(tick, 1000);
        return START_NOT_STICKY;
    }

    @Override
    public IBinder onBind(Intent intent) {
        MainActivity.note("묶임");
        return new Local();
    }

    @Override
    public boolean onUnbind(Intent intent) {
        MainActivity.note("풀림");
        return false;
    }

    @Override
    public void onDestroy() {
        handler.removeCallbacks(tick);
        MainActivity.note("없앰");
    }
}
