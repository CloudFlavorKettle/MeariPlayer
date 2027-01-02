/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.net.wifi;

/** 기억해 둔 와이파이 하나. 메아리에서는 만들어지지 않는다. */
public class WifiConfiguration {
    public int networkId;
    public int status;
    public String SSID;
    public String BSSID;
    public String preSharedKey;
    public boolean hiddenSSID;
}
