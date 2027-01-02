package dev.meari.alarm;

import android.app.Activity;
import android.app.AlarmManager;
import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.ServiceConnection;
import android.os.Bundle;
import android.os.IBinder;
import android.os.PowerManager;
import android.os.SystemClock;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

/**
 * 알림·알람·서비스·방송 받기 테스트 앱. 일어난 일을 차례로 "기록" 줄에 적는다.
 */
public class MainActivity extends Activity {
    static final String ACTION_TICK = "dev.meari.alarm.TICK";
    static final String ACTION_RING = "dev.meari.alarm.RING";

    /** 일어난 일들 (서비스와 받는 것도 여기에 적는다). */
    static final StringBuilder log = new StringBuilder();
    static MainActivity shown;

    static void note(String what) {
        if (log.length() > 0) {
            log.append(' ');
        }
        log.append(what);
        if (shown != null) {
            shown.logText.setText("기록: " + log);
        }
    }

    TextView logText;
    private TickService bound;

    private final BroadcastReceiver ticks = new BroadcastReceiver() {
        public void onReceive(Context context, Intent intent) {
            note("받음" + intent.getIntExtra("n", -1));
        }
    };

    private final ServiceConnection connection = new ServiceConnection() {
        public void onServiceConnected(ComponentName name, IBinder service) {
            bound = ((TickService.Local) service).service();
            note("이어짐:" + name.getShortClassName() + bound.created);
        }

        public void onServiceDisconnected(ComponentName name) {
            note("끊김");
        }
    };

    private Button button(LinearLayout root, String text, View.OnClickListener listener) {
        Button button = new Button(this);
        button.setText(text);
        button.setOnClickListener(listener);
        root.addView(button);
        return button;
    }

    private PendingIntent ring(int flags) {
        return PendingIntent.getBroadcast(this, 1, new Intent(this, Ring.class)
                .setAction(ACTION_RING), flags);
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        shown = this;
        log.setLength(0);
        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        logText = new TextView(this);
        logText.setLines(5);
        logText.setText("기록:");
        root.addView(logText);
        final NotificationManager notifications =
                (NotificationManager) getSystemService(NOTIFICATION_SERVICE);
        final AlarmManager alarms = (AlarmManager) getSystemService(ALARM_SERVICE);

        button(root, "알림", new View.OnClickListener() {
            public void onClick(View v) {
                notifications.createNotificationChannel(new NotificationChannel("기본", "기본 알림",
                        NotificationManager.IMPORTANCE_DEFAULT));
                PendingIntent open = PendingIntent.getActivity(MainActivity.this, 0,
                        new Intent(MainActivity.this, DetailActivity.class).putExtra("from", "알림"),
                        PendingIntent.FLAG_UPDATE_CURRENT);
                Notification made = new Notification.Builder(MainActivity.this)
                        .setContentTitle("메아리 알람")
                        .setContentText("눌러서 열기")
                        .setSmallIcon(android.R.drawable.ic_dialog_info)
                        .setContentIntent(open)
                        .setAutoCancel(true)
                        .build();
                notifications.notify(7, made);
                note("알림" + (notifications.getNotificationChannel("기본") != null));
            }
        });
        button(root, "거두기", new View.OnClickListener() {
            public void onClick(View v) {
                notifications.cancelAll();
                note("거둠");
            }
        });
        button(root, "알람 3초", new View.OnClickListener() {
            public void onClick(View v) {
                alarms.set(AlarmManager.ELAPSED_REALTIME, SystemClock.elapsedRealtime() + 3000,
                        ring(PendingIntent.FLAG_UPDATE_CURRENT));
                // 같은 부탁으로 만든 표는 같은 것이다.
                note("맡김" + (ring(PendingIntent.FLAG_NO_CREATE) == ring(0)));
            }
        });
        button(root, "알람 취소", new View.OnClickListener() {
            public void onClick(View v) {
                alarms.cancel(ring(0));
                note("취소");
            }
        });
        button(root, "되풀이", new View.OnClickListener() {
            public void onClick(View v) {
                alarms.setRepeating(AlarmManager.RTC, System.currentTimeMillis() + 1000, 2000,
                        ring(0));
                note("되풀이");
            }
        });
        button(root, "서비스 시작", new View.OnClickListener() {
            public void onClick(View v) {
                ComponentName name = startService(new Intent(MainActivity.this, TickService.class)
                        .putExtra("times", 3));
                note("시작:" + name.getShortClassName());
            }
        });
        button(root, "서비스 멈춤", new View.OnClickListener() {
            public void onClick(View v) {
                note("멈춤" + stopService(new Intent(MainActivity.this, TickService.class)));
            }
        });
        button(root, "잇기", new View.OnClickListener() {
            public void onClick(View v) {
                if (bound == null) {
                    note("잇기" + bindService(new Intent(MainActivity.this, TickService.class),
                            connection, BIND_AUTO_CREATE));
                } else {
                    unbindService(connection);
                    bound = null;
                    note("풀기");
                }
            }
        });
        setContentView(root);

        registerReceiver(ticks, new IntentFilter(ACTION_TICK));
        PowerManager power = (PowerManager) getSystemService(POWER_SERVICE);
        PowerManager.WakeLock lock = power.newWakeLock(PowerManager.PARTIAL_WAKE_LOCK, "메아리");
        lock.acquire();
        boolean held = lock.isHeld();
        lock.release();
        note("준비" + held + lock.isHeld() + power.isInteractive());
    }

    @Override
    protected void onDestroy() {
        unregisterReceiver(ticks);
        try {
            unregisterReceiver(ticks);
        } catch (IllegalArgumentException e) {
            note("이미뺌");
        }
        shown = null;
        super.onDestroy();
    }
}
