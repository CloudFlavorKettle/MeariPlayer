/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.android;

import android.app.Activity;

/**
 * 권한 묻기. 메아리는 앱을 앱 폴더 안에 가둬 두고, 권한이 지키는 것들(연락처, 위치, 카메라
 * 등)은 아예 없다. 그래서 사용자에게 묻지 않고, 폰에서처럼 메인 스레드의 다음 차례에
 * "허락됨"이라고 답한다.
 */
public final class Permissions {
    private Permissions() {
    }

    public static void request(final Activity activity, String[] permissions,
            final int requestCode) {
        final String[] asked = permissions == null ? new String[0] : permissions.clone();
        final int[] results = new int[asked.length];
        Host.postToMain(new Runnable() {
            @Override
            public void run() {
                activity.onRequestPermissionsResult(requestCode, asked, results);
            }
        }, 0);
    }
}
