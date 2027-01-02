/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.content.Context;

/** 기기를 돌린 각도를 듣는 것. 컴퓨터에는 그 센서가 없어서 불리지 않는다. */
public abstract class OrientationEventListener {
    public static final int ORIENTATION_UNKNOWN = -1;

    public OrientationEventListener(Context context) {
    }

    public OrientationEventListener(Context context, int rate) {
    }

    public void enable() {
    }

    public void disable() {
    }

    public boolean canDetectOrientation() {
        return false;
    }

    public abstract void onOrientationChanged(int orientation);
}
