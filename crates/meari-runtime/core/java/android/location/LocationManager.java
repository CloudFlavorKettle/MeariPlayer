/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.location;

import android.app.PendingIntent;
import android.os.Looper;
import java.util.ArrayList;
import java.util.List;

/**
 * 위치를 알려 주는 창구. 메아리에는 위치를 아는 장치가 없으므로 폰에서 위치가 꺼져 있을 때처럼
 * 답한다: 쓸 수 있는 장치가 없고, 마지막으로 안 자리도 없고, 알려 달라는 것은 받기만 한다.
 */
public class LocationManager {
    public static final String NETWORK_PROVIDER = "network";
    public static final String GPS_PROVIDER = "gps";
    public static final String PASSIVE_PROVIDER = "passive";
    public static final String KEY_PROXIMITY_ENTERING = "entering";
    public static final String KEY_STATUS_CHANGED = "status";
    public static final String KEY_PROVIDER_ENABLED = "providerEnabled";
    public static final String KEY_LOCATION_CHANGED = "location";
    public static final String PROVIDERS_CHANGED_ACTION = "android.location.PROVIDERS_CHANGED";
    public static final String MODE_CHANGED_ACTION = "android.location.MODE_CHANGED";

    public LocationManager() {
    }

    public List<String> getAllProviders() { return new ArrayList<String>(); }
    public List<String> getProviders(boolean enabledOnly) { return new ArrayList<String>(); }
    public List<String> getProviders(Criteria criteria, boolean enabledOnly) { return new ArrayList<String>(); }
    public String getBestProvider(Criteria criteria, boolean enabledOnly) { return null; }
    public LocationProvider getProvider(String name) { return null; }
    public boolean isProviderEnabled(String provider) { return false; }
    public boolean isLocationEnabled() { return false; }
    public Location getLastKnownLocation(String provider) { return null; }

    public void requestLocationUpdates(String provider, long minTime, float minDistance,
            LocationListener listener) {
        dev.meari.android.Host.notice("LocationManager.requestLocationUpdates (위치 장치 없음)");
    }

    public void requestLocationUpdates(String provider, long minTime, float minDistance,
            LocationListener listener, Looper looper) {
        requestLocationUpdates(provider, minTime, minDistance, listener);
    }

    public void requestLocationUpdates(long minTime, float minDistance, Criteria criteria,
            LocationListener listener, Looper looper) {
        requestLocationUpdates((String) null, minTime, minDistance, listener);
    }

    public void requestLocationUpdates(String provider, long minTime, float minDistance,
            PendingIntent intent) {
        requestLocationUpdates(provider, minTime, minDistance, (LocationListener) null);
    }

    public void requestSingleUpdate(String provider, LocationListener listener, Looper looper) {
        requestLocationUpdates(provider, 0, 0, listener);
    }

    public void removeUpdates(LocationListener listener) {
    }

    public void removeUpdates(PendingIntent intent) {
    }
}
