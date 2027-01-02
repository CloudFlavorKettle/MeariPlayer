/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.net.wifi;

import java.util.ArrayList;
import java.util.List;

/** 와이파이. 메아리는 인터넷에 나가지 않는다: 꺼져 있고 이어진 곳이 없다고 답한다. */
public class WifiManager {
    public static final int WIFI_STATE_DISABLING = 0;
    public static final int WIFI_STATE_DISABLED = 1;
    public static final int WIFI_STATE_ENABLING = 2;
    public static final int WIFI_STATE_ENABLED = 3;
    public static final int WIFI_STATE_UNKNOWN = 4;
    public static final int WIFI_MODE_FULL = 1;
    public static final int WIFI_MODE_SCAN_ONLY = 2;
    public static final int WIFI_MODE_FULL_HIGH_PERF = 3;
    public static final String WIFI_STATE_CHANGED_ACTION = "android.net.wifi.WIFI_STATE_CHANGED";
    public static final String NETWORK_STATE_CHANGED_ACTION = "android.net.wifi.STATE_CHANGE";
    public static final String SCAN_RESULTS_AVAILABLE_ACTION = "android.net.wifi.SCAN_RESULTS";
    public static final String EXTRA_WIFI_STATE = "wifi_state";

    public boolean isWifiEnabled() {
        return false;
    }

    public int getWifiState() {
        return WIFI_STATE_DISABLED;
    }

    public boolean setWifiEnabled(boolean enabled) {
        dev.meari.android.Host.notice("WifiManager.setWifiEnabled (와이파이 없음)");
        return false;
    }

    public WifiInfo getConnectionInfo() {
        return new WifiInfo();
    }

    public boolean startScan() {
        return false;
    }

    public List<ScanResult> getScanResults() {
        return new ArrayList<ScanResult>();
    }

    public List<WifiConfiguration> getConfiguredNetworks() {
        return new ArrayList<WifiConfiguration>();
    }

    public android.net.DhcpInfo getDhcpInfo() {
        return new android.net.DhcpInfo();
    }

    public static int calculateSignalLevel(int rssi, int numLevels) {
        return 0;
    }

    public WifiLock createWifiLock(int lockType, String tag) {
        return new WifiLock();
    }

    public WifiLock createWifiLock(String tag) {
        return new WifiLock();
    }

    public MulticastLock createMulticastLock(String tag) {
        return new MulticastLock();
    }

    /** 와이파이를 켜 두라는 부탁: 받기만 한다. */
    public class WifiLock {
        private boolean held;

        public void acquire() {
            held = true;
        }

        public void release() {
            held = false;
        }

        public boolean isHeld() {
            return held;
        }

        public void setReferenceCounted(boolean refCounted) {
        }
    }

    public class MulticastLock {
        private boolean held;

        public void acquire() {
            held = true;
        }

        public void release() {
            held = false;
        }

        public boolean isHeld() {
            return held;
        }

        public void setReferenceCounted(boolean refCounted) {
        }
    }
}
