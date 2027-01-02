/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

import dev.meari.android.Host;

/**
 * 이 앱이 도는 프로그램(프로세스)에 대해 묻는 곳. 메아리에서 앱은 앱 창 하나이고 자바 스레드는
 * 운영체제의 스레드가 아니라서, 번호들은 지어낸 값이고 우선순위는 받기만 한다.
 */
public class Process {
    public static final int SYSTEM_UID = 1000;
    public static final int FIRST_APPLICATION_UID = 10000;
    public static final int LAST_APPLICATION_UID = 19999;
    public static final int THREAD_PRIORITY_DEFAULT = 0;
    public static final int THREAD_PRIORITY_LOWEST = 19;
    public static final int THREAD_PRIORITY_BACKGROUND = 10;
    public static final int THREAD_PRIORITY_FOREGROUND = -2;
    public static final int THREAD_PRIORITY_DISPLAY = -4;
    public static final int THREAD_PRIORITY_URGENT_DISPLAY = -8;
    public static final int THREAD_PRIORITY_AUDIO = -16;
    public static final int THREAD_PRIORITY_URGENT_AUDIO = -19;
    public static final int THREAD_PRIORITY_MORE_FAVORABLE = -1;
    public static final int THREAD_PRIORITY_LESS_FAVORABLE = 1;
    public static final int SIGNAL_QUIT = 3;
    public static final int SIGNAL_KILL = 9;
    public static final int SIGNAL_USR1 = 10;

    private static final int PID = 1;

    public static int myPid() {
        return PID;
    }

    public static int myTid() {
        return PID + (int) Thread.currentThread().getId();
    }

    public static int myUid() {
        return FIRST_APPLICATION_UID;
    }

    public static boolean is64Bit() {
        return true;
    }

    public static boolean isIsolated() {
        return false;
    }

    public static void setThreadPriority(int priority) {
    }

    public static void setThreadPriority(int tid, int priority) {
    }

    public static int getThreadPriority(int tid) {
        return THREAD_PRIORITY_DEFAULT;
    }

    public static long getElapsedCpuTime() {
        return SystemClock.uptimeMillis();
    }

    public static long getStartElapsedRealtime() {
        return 0;
    }

    public static long getStartUptimeMillis() {
        return 0;
    }

    /** 자기 자신을 끝내는 것만 된다 (앱을 끈다). */
    public static void killProcess(int pid) {
        if (pid == PID) {
            System.exit(0);
        } else {
            Host.notice("Process.killProcess (다른 프로그램은 끝내지 못한다)");
        }
    }

    public static void sendSignal(int pid, int signal) {
        if (signal == SIGNAL_KILL) {
            killProcess(pid);
        }
    }
}
