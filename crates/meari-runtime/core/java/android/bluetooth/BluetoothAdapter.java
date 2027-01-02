/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.bluetooth;

/** 블루투스. 메아리에는 없다: 폰에서 블루투스가 없는 기기가 하듯 "없다"(null)고 답한다. */
public final class BluetoothAdapter {
    public static final String ACTION_REQUEST_ENABLE = "android.bluetooth.adapter.action.REQUEST_ENABLE";
    public static final String ACTION_REQUEST_DISCOVERABLE =
            "android.bluetooth.adapter.action.REQUEST_DISCOVERABLE";
    public static final String ACTION_STATE_CHANGED = "android.bluetooth.adapter.action.STATE_CHANGED";
    public static final String EXTRA_DISCOVERABLE_DURATION =
            "android.bluetooth.adapter.extra.DISCOVERABLE_DURATION";
    public static final int STATE_OFF = 10;
    public static final int STATE_ON = 12;

    private BluetoothAdapter() {
    }

    public static BluetoothAdapter getDefaultAdapter() {
        dev.meari.android.Host.notice("BluetoothAdapter.getDefaultAdapter (블루투스가 없습니다)");
        return null;
    }

    public boolean isEnabled() {
        return false;
    }

    public int getState() {
        return STATE_OFF;
    }

    public String getName() {
        return null;
    }
}
