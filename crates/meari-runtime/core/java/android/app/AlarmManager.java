/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import dev.meari.android.Host;
import java.util.HashMap;

/**
 * 정해진 때에 할 일(PendingIntent)을 하게 하는 것. 메아리에서는 앱이 떠 있는 동안에만 울린다:
 * 앱을 끄면 맡겨 둔 알람은 사라지고, 꺼진 앱을 깨우지 못한다.
 */
public class AlarmManager {
    public static final int RTC_WAKEUP = 0;
    public static final int RTC = 1;
    public static final int ELAPSED_REALTIME_WAKEUP = 2;
    public static final int ELAPSED_REALTIME = 3;
    public static final long INTERVAL_FIFTEEN_MINUTES = 15 * 60 * 1000;
    public static final long INTERVAL_HALF_HOUR = 2 * INTERVAL_FIFTEEN_MINUTES;
    public static final long INTERVAL_HOUR = 2 * INTERVAL_HALF_HOUR;
    public static final long INTERVAL_HALF_DAY = 12 * INTERVAL_HOUR;
    public static final long INTERVAL_DAY = 2 * INTERVAL_HALF_DAY;

    public interface OnAlarmListener {
        void onAlarm();
    }

    /** 사용자에게 보이는 알람(자명종)의 때와, 눌렀을 때 열 것. */
    public static final class AlarmClockInfo {
        private final long triggerTime;
        private final PendingIntent showIntent;

        public AlarmClockInfo(long triggerTime, PendingIntent showIntent) {
            this.triggerTime = triggerTime;
            this.showIntent = showIntent;
        }

        public long getTriggerTime() {
            return triggerTime;
        }

        public PendingIntent getShowIntent() {
            return showIntent;
        }
    }

    private static final Handler handler = new Handler(Looper.getMainLooper());
    /** 맡겨 둔 알람들 (할 일 또는 듣는 것 → 예약해 둔 것). */
    private static final HashMap<Object, Runnable> alarms = new HashMap<Object, Runnable>();
    private static boolean told;

    private static long delay(int type, long triggerAt) {
        long now = type == RTC || type == RTC_WAKEUP
                ? System.currentTimeMillis() : SystemClock.elapsedRealtime();
        return Math.max(0, triggerAt - now);
    }

    private static void schedule(final Object key, final int type, long triggerAt,
            final long interval) {
        if (key == null) {
            return;
        }
        if (!told) {
            told = true;
            Host.notice("AlarmManager (앱이 떠 있는 동안에만 울림)");
        }
        remove(key);
        Runnable fire = new Runnable() {
            @Override
            public void run() {
                if (alarms.get(key) != this) {
                    return;
                }
                if (interval > 0) {
                    handler.postDelayed(this, interval);
                } else {
                    alarms.remove(key);
                }
                if (key instanceof PendingIntent) {
                    try {
                        ((PendingIntent) key).send();
                    } catch (PendingIntent.CanceledException e) {
                        alarms.remove(key);
                        handler.removeCallbacks(this);
                    }
                } else {
                    ((OnAlarmListener) key).onAlarm();
                }
            }
        };
        alarms.put(key, fire);
        handler.postDelayed(fire, delay(type, triggerAt));
    }

    private static void remove(Object key) {
        Runnable old = alarms.remove(key);
        if (old != null) {
            handler.removeCallbacks(old);
        }
    }

    public void set(int type, long triggerAtMillis, PendingIntent operation) {
        schedule(operation, type, triggerAtMillis, 0);
    }

    public void set(int type, long triggerAtMillis, String tag, OnAlarmListener listener,
            Handler targetHandler) {
        schedule(listener, type, triggerAtMillis, 0);
    }

    public void setExact(int type, long triggerAtMillis, PendingIntent operation) {
        schedule(operation, type, triggerAtMillis, 0);
    }

    public void setExact(int type, long triggerAtMillis, String tag, OnAlarmListener listener,
            Handler targetHandler) {
        schedule(listener, type, triggerAtMillis, 0);
    }

    public void setWindow(int type, long windowStartMillis, long windowLengthMillis,
            PendingIntent operation) {
        schedule(operation, type, windowStartMillis, 0);
    }

    public void setAndAllowWhileIdle(int type, long triggerAtMillis, PendingIntent operation) {
        schedule(operation, type, triggerAtMillis, 0);
    }

    public void setExactAndAllowWhileIdle(int type, long triggerAtMillis,
            PendingIntent operation) {
        schedule(operation, type, triggerAtMillis, 0);
    }

    public void setRepeating(int type, long triggerAtMillis, long intervalMillis,
            PendingIntent operation) {
        schedule(operation, type, triggerAtMillis, Math.max(1, intervalMillis));
    }

    public void setInexactRepeating(int type, long triggerAtMillis, long intervalMillis,
            PendingIntent operation) {
        schedule(operation, type, triggerAtMillis, Math.max(1, intervalMillis));
    }

    public void setAlarmClock(AlarmClockInfo info, PendingIntent operation) {
        schedule(operation, RTC_WAKEUP, info.getTriggerTime(), 0);
    }

    public AlarmClockInfo getNextAlarmClock() {
        return null;
    }

    public void cancel(PendingIntent operation) {
        if (operation != null) {
            remove(operation);
        }
    }

    public void cancel(OnAlarmListener listener) {
        if (listener != null) {
            remove(listener);
        }
    }

    public boolean canScheduleExactAlarms() {
        return true;
    }

    public void setTime(long millis) {
    }

    public void setTimeZone(String timeZone) {
    }
}
