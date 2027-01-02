/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app.job;

import android.app.Service;
import android.content.Intent;
import android.os.IBinder;

/** 나중에 할 일을 하는 서비스. 메아리에는 그 일을 돌려 주는 것이 없어 불리지 않는다. */
public abstract class JobService extends Service {
    public static final String PERMISSION_BIND = "android.permission.BIND_JOB_SERVICE";

    public abstract boolean onStartJob(JobParameters params);

    public abstract boolean onStopJob(JobParameters params);

    public final void jobFinished(JobParameters params, boolean needsReschedule) {
    }

    @Override
    public final IBinder onBind(Intent intent) {
        return null;
    }
}
