/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app.job;

import android.os.PersistableBundle;

public class JobParameters {
    JobParameters() {
    }

    public int getJobId() {
        return 0;
    }

    public PersistableBundle getExtras() {
        return new PersistableBundle();
    }

    public boolean isOverrideDeadlineExpired() {
        return false;
    }
}
