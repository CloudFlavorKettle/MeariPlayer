/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.net;

/** 연결 하나의 상태. 메아리는 인터넷에 나가지 않으므로 만들어지는 일이 없다. */
public class NetworkInfo {
    public enum State {
        CONNECTING, CONNECTED, SUSPENDED, DISCONNECTING, DISCONNECTED, UNKNOWN
    }

    public enum DetailedState {
        IDLE, SCANNING, CONNECTING, AUTHENTICATING, OBTAINING_IPADDR, CONNECTED, SUSPENDED,
        DISCONNECTING, DISCONNECTED, FAILED, BLOCKED, VERIFYING_POOR_LINK, CAPTIVE_PORTAL_CHECK
    }

    private final int type;

    public NetworkInfo(int type, int subtype, String typeName, String subtypeName) {
        this.type = type;
    }

    public int getType() { return type; }
    public int getSubtype() { return 0; }
    public String getTypeName() { return "NONE"; }
    public String getSubtypeName() { return ""; }
    public boolean isConnectedOrConnecting() { return false; }
    public boolean isConnected() { return false; }
    public boolean isAvailable() { return false; }
    public boolean isFailover() { return false; }
    public boolean isRoaming() { return false; }
    public State getState() { return State.DISCONNECTED; }
    public DetailedState getDetailedState() { return DetailedState.DISCONNECTED; }
    public String getReason() { return null; }
    public String getExtraInfo() { return null; }
}
