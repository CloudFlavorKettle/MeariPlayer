/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app.job;

import java.util.ArrayList;
import java.util.List;

/**
 * 나중에(조건이 맞을 때) 할 일을 맡기는 곳. 메아리는 앱 창이 열려 있는 동안만 돌고 그런 일을 돌려
 * 주는 것이 없다: 맡기면 실패했다고 답한다.
 */
public class JobScheduler {
    public static final int RESULT_FAILURE = 0;
    public static final int RESULT_SUCCESS = 1;

    public int schedule(JobInfo job) {
        dev.meari.android.Host.notice("JobScheduler.schedule (나중에 할 일 맡기기 없음)");
        return RESULT_FAILURE;
    }

    public void cancel(int jobId) {
    }

    public void cancelAll() {
    }

    public List<JobInfo> getAllPendingJobs() {
        return new ArrayList<JobInfo>();
    }

    public JobInfo getPendingJob(int jobId) {
        return null;
    }
}
