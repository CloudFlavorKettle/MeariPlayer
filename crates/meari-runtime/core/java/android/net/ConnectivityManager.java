/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.net;

/**
 * 인터넷 연결의 상태를 묻는 창구. 메아리는 인터넷에 나가지 않으므로 폰이 비행기 방식일 때처럼
 * 답한다: 켜진 연결이 없다. 연결이 바뀔 때 알려 달라는 것은 받기만 한다 (바뀌지 않는다).
 */
public class ConnectivityManager {
    public static final String CONNECTIVITY_ACTION = "android.net.conn.CONNECTIVITY_CHANGE";
    public static final String EXTRA_NO_CONNECTIVITY = "noConnectivity";
    public static final String EXTRA_NETWORK_INFO = "networkInfo";
    public static final int TYPE_NONE = -1;
    public static final int TYPE_MOBILE = 0;
    public static final int TYPE_WIFI = 1;
    public static final int TYPE_WIMAX = 6;
    public static final int TYPE_BLUETOOTH = 7;
    public static final int TYPE_ETHERNET = 9;
    public static final int TYPE_VPN = 17;
    public static final int RESTRICT_BACKGROUND_STATUS_DISABLED = 1;

    public static class NetworkCallback {
        public void onAvailable(Network network) {
        }

        public void onLosing(Network network, int maxMsToLive) {
        }

        public void onLost(Network network) {
        }

        public void onUnavailable() {
        }

        public void onCapabilitiesChanged(Network network, NetworkCapabilities capabilities) {
        }
    }

    public interface OnNetworkActiveListener {
        void onNetworkActive();
    }

    public ConnectivityManager() {
    }

    public NetworkInfo getActiveNetworkInfo() { return null; }
    public NetworkInfo getNetworkInfo(int networkType) { return null; }
    public NetworkInfo getNetworkInfo(Network network) { return null; }
    public NetworkInfo[] getAllNetworkInfo() { return new NetworkInfo[0]; }
    public Network getActiveNetwork() { return null; }
    public Network[] getAllNetworks() { return new Network[0]; }
    public NetworkCapabilities getNetworkCapabilities(Network network) { return null; }
    public boolean isActiveNetworkMetered() { return false; }
    public boolean isDefaultNetworkActive() { return false; }
    public boolean getBackgroundDataSetting() { return false; }
    public int getRestrictBackgroundStatus() { return RESTRICT_BACKGROUND_STATUS_DISABLED; }

    public void registerNetworkCallback(NetworkRequest request, NetworkCallback callback) {
    }

    public void registerDefaultNetworkCallback(NetworkCallback callback) {
    }

    public void requestNetwork(NetworkRequest request, NetworkCallback callback) {
    }

    public void unregisterNetworkCallback(NetworkCallback callback) {
    }

    public void addDefaultNetworkActiveListener(OnNetworkActiveListener l) {
    }

    public void removeDefaultNetworkActiveListener(OnNetworkActiveListener l) {
    }

    public static boolean isNetworkTypeValid(int networkType) {
        return networkType >= 0 && networkType <= 17;
    }
}
