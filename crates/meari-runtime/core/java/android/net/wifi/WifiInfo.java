/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.net.wifi;

/** 이어진 와이파이에 대한 것. 이어진 곳이 없을 때의 값들이다. */
public class WifiInfo {
    public static final String LINK_SPEED_UNITS = "Mbps";

    public String getSSID() {
        return "<unknown ssid>";
    }

    public String getBSSID() {
        return null;
    }

    public int getRssi() {
        return -127;
    }

    public int getLinkSpeed() {
        return -1;
    }

    public int getFrequency() {
        return -1;
    }

    public String getMacAddress() {
        return "02:00:00:00:00:00";
    }

    public int getNetworkId() {
        return -1;
    }

    public int getIpAddress() {
        return 0;
    }

    public boolean getHiddenSSID() {
        return false;
    }
}
