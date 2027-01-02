/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.bluetooth;

import java.util.ArrayList;
import java.util.List;

/** 블루투스를 다루는 곳. 메아리에는 블루투스가 없다: 어댑터는 null이고 이어진 기기도 없다. */
public final class BluetoothManager {
    public BluetoothAdapter getAdapter() {
        return BluetoothAdapter.getDefaultAdapter();
    }

    public List<BluetoothDevice> getConnectedDevices(int profile) {
        return new ArrayList<BluetoothDevice>();
    }

    public int getConnectionState(BluetoothDevice device, int profile) {
        return 0;
    }
}
