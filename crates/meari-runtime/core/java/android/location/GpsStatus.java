/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.location;

import java.util.ArrayList;

/** 위성 신호의 상태. 메아리에는 위치 장치가 없어 만들어지지 않고 알려 주는 일도 없다. */
public final class GpsStatus {
    public static final int GPS_EVENT_STARTED = 1;
    public static final int GPS_EVENT_STOPPED = 2;
    public static final int GPS_EVENT_FIRST_FIX = 3;
    public static final int GPS_EVENT_SATELLITE_STATUS = 4;

    public interface Listener {
        void onGpsStatusChanged(int event);
    }

    public interface NmeaListener {
        void onNmeaReceived(long timestamp, String nmea);
    }

    GpsStatus() {
    }

    public int getTimeToFirstFix() {
        return 0;
    }

    public Iterable<GpsSatellite> getSatellites() {
        return new ArrayList<GpsSatellite>();
    }

    public int getMaxSatellites() {
        return 0;
    }
}
