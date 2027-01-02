/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app.admin;

import android.content.ComponentName;

/** 기기 관리: 메아리에는 없다. 관리자가 아니라고 답하고, 잠그라는 말은 알림만 남긴다. */
public class DevicePolicyManager {
    public static final String ACTION_ADD_DEVICE_ADMIN = "android.app.action.ADD_DEVICE_ADMIN";
    public static final String EXTRA_DEVICE_ADMIN = "android.app.extra.DEVICE_ADMIN";
    public static final String EXTRA_ADD_EXPLANATION = "android.app.extra.ADD_EXPLANATION";

    public boolean isAdminActive(ComponentName admin) {
        return false;
    }

    public void lockNow() {
        dev.meari.android.Host.notice("DevicePolicyManager.lockNow (기기 관리 없음)");
    }

    public void removeActiveAdmin(ComponentName admin) {
    }

    public boolean isDeviceOwnerApp(String packageName) {
        return false;
    }

    public boolean isProfileOwnerApp(String packageName) {
        return false;
    }
}
