/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app.job;

import android.content.ComponentName;
import android.os.PersistableBundle;

/** 나중에 할 일 하나의 조건. 값을 담기만 한다. */
public class JobInfo {
    public static final int NETWORK_TYPE_NONE = 0;
    public static final int NETWORK_TYPE_ANY = 1;
    public static final int NETWORK_TYPE_UNMETERED = 2;
    public static final int BACKOFF_POLICY_LINEAR = 0;
    public static final int BACKOFF_POLICY_EXPONENTIAL = 1;

    private final int id;
    private final ComponentName service;
    private PersistableBundle extras = new PersistableBundle();
    private long interval;
    private boolean periodic;
    private boolean persisted;

    private JobInfo(int id, ComponentName service) {
        this.id = id;
        this.service = service;
    }

    public int getId() {
        return id;
    }

    public ComponentName getService() {
        return service;
    }

    public PersistableBundle getExtras() {
        return extras;
    }

    public boolean isPeriodic() {
        return periodic;
    }

    public boolean isPersisted() {
        return persisted;
    }

    public long getIntervalMillis() {
        return interval;
    }

    public static final class Builder {
        private final JobInfo job;

        public Builder(int jobId, ComponentName jobService) {
            job = new JobInfo(jobId, jobService);
        }

        public Builder setExtras(PersistableBundle extras) {
            job.extras = extras;
            return this;
        }

        public Builder setRequiredNetworkType(int networkType) { return this; }
        public Builder setRequiresCharging(boolean requiresCharging) { return this; }
        public Builder setRequiresDeviceIdle(boolean requiresDeviceIdle) { return this; }
        public Builder setMinimumLatency(long minLatencyMillis) { return this; }
        public Builder setOverrideDeadline(long maxExecutionDelayMillis) { return this; }
        public Builder setBackoffCriteria(long initialBackoffMillis, int backoffPolicy) { return this; }

        public Builder setPeriodic(long intervalMillis) {
            job.periodic = true;
            job.interval = intervalMillis;
            return this;
        }

        public Builder setPersisted(boolean isPersisted) {
            job.persisted = isPersisted;
            return this;
        }

        public JobInfo build() {
            return job;
        }
    }
}
