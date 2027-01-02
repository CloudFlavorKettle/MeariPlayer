/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import java.util.ArrayList;
import java.util.List;

/** 돌고 있는 앱들을 묻는 창구. 메아리에서는 앱이 자기 자신밖에 보지 못한다. */
public class ActivityManager {
    /** 최근 앱 목록에 보일 이름과 그림. 메아리에는 그 목록이 없다. */
    public static class TaskDescription {
        private final String label;

        public TaskDescription() {
            this(null);
        }

        public TaskDescription(String label) {
            this.label = label;
        }

        public TaskDescription(String label, android.graphics.Bitmap icon) {
            this(label);
        }

        public TaskDescription(String label, android.graphics.Bitmap icon, int colorPrimary) {
            this(label);
        }

        public String getLabel() {
            return label;
        }
    }

    public static class MemoryInfo {
        public long availMem;
        public long totalMem;
        public long threshold;
        public boolean lowMemory;
    }

    public static class RunningAppProcessInfo {
        public static final int IMPORTANCE_FOREGROUND = 100;
        public static final int IMPORTANCE_VISIBLE = 200;
        public static final int IMPORTANCE_BACKGROUND = 400;
        public String processName;
        public int pid;
        public int uid;
        public int importance = IMPORTANCE_FOREGROUND;
        public String[] pkgList;
    }

    public static class RunningServiceInfo {
        public android.content.ComponentName service;
        public boolean foreground;
        public boolean started;
    }

    private final android.content.Context context;

    public ActivityManager(android.content.Context context) {
        this.context = context;
    }

    /** 메모리 한도가 없다: 넉넉하다고 답한다. */
    public void getMemoryInfo(MemoryInfo outInfo) {
        outInfo.totalMem = 4L << 30;
        outInfo.availMem = 2L << 30;
        outInfo.threshold = 64L << 20;
        outInfo.lowMemory = false;
    }

    public int getMemoryClass() {
        return 256;
    }

    public int getLargeMemoryClass() {
        return 512;
    }

    public boolean isLowRamDevice() {
        return false;
    }

    public List<RunningAppProcessInfo> getRunningAppProcesses() {
        ArrayList<RunningAppProcessInfo> list = new ArrayList<RunningAppProcessInfo>();
        RunningAppProcessInfo self = new RunningAppProcessInfo();
        self.processName = context.getPackageName();
        self.pid = android.os.Process.myPid();
        self.uid = android.os.Process.myUid();
        self.pkgList = new String[] {self.processName};
        list.add(self);
        return list;
    }

    /** 돌고 있는 서비스는 알려 주지 않는다 (폰도 요즘은 자기 것만 알려 준다). */
    public List<RunningServiceInfo> getRunningServices(int maxNum) {
        return new ArrayList<RunningServiceInfo>();
    }

    public int getLockTaskModeState() {
        return 0;
    }

    public boolean isInLockTaskMode() {
        return false;
    }

    public static boolean isUserAMonkey() {
        return false;
    }

    public static boolean isRunningInTestHarness() {
        return false;
    }
}
