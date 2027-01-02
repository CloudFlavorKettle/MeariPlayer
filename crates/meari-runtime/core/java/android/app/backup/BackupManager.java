/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app.backup;

import android.content.Context;

/** 앱 자료를 구글에 백업해 달라고 하는 곳. 메아리에는 백업이 없어 받기만 한다. */
public class BackupManager {
    public BackupManager(Context context) {
    }

    public void dataChanged() {
    }

    public static void dataChanged(String packageName) {
    }
}
