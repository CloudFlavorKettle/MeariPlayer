/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.location;

import android.os.Bundle;
import android.os.Parcel;
import android.os.Parcelable;

/** 지구 위의 한 자리. 값을 담기만 한다 (메아리에는 위치를 알려 주는 장치가 없다). */
public class Location implements Parcelable {
    public static final int FORMAT_DEGREES = 0;
    public static final int FORMAT_MINUTES = 1;
    public static final int FORMAT_SECONDS = 2;

    private String provider;
    private long time;
    private long elapsedNanos;
    private double latitude;
    private double longitude;
    private double altitude;
    private float speed;
    private float bearing;
    private float accuracy;
    private boolean hasAltitude;
    private boolean hasSpeed;
    private boolean hasBearing;
    private boolean hasAccuracy;
    private Bundle extras;

    public Location(String provider) {
        this.provider = provider;
    }

    public Location(Location l) {
        set(l);
    }

    public void set(Location l) {
        provider = l.provider;
        time = l.time;
        elapsedNanos = l.elapsedNanos;
        latitude = l.latitude;
        longitude = l.longitude;
        altitude = l.altitude;
        speed = l.speed;
        bearing = l.bearing;
        accuracy = l.accuracy;
        hasAltitude = l.hasAltitude;
        hasSpeed = l.hasSpeed;
        hasBearing = l.hasBearing;
        hasAccuracy = l.hasAccuracy;
        extras = l.extras;
    }

    public void reset() {
        set(new Location((String) null));
    }

    /** 두 자리 사이의 거리(미터)와 방향(도). 지구를 공으로 보고 셈한다. */
    public static void distanceBetween(double startLatitude, double startLongitude,
            double endLatitude, double endLongitude, float[] results) {
        if (results == null || results.length < 1) {
            throw new IllegalArgumentException("results is null or has length < 1");
        }
        double lat1 = Math.toRadians(startLatitude);
        double lat2 = Math.toRadians(endLatitude);
        double dLat = lat2 - lat1;
        double dLon = Math.toRadians(endLongitude - startLongitude);
        double a = Math.sin(dLat / 2) * Math.sin(dLat / 2)
                + Math.cos(lat1) * Math.cos(lat2) * Math.sin(dLon / 2) * Math.sin(dLon / 2);
        results[0] = (float) (6371008.8 * 2 * Math.atan2(Math.sqrt(a), Math.sqrt(1 - a)));
        if (results.length > 1) {
            double y = Math.sin(dLon) * Math.cos(lat2);
            double x = Math.cos(lat1) * Math.sin(lat2)
                    - Math.sin(lat1) * Math.cos(lat2) * Math.cos(dLon);
            results[1] = (float) Math.toDegrees(Math.atan2(y, x));
            if (results.length > 2) {
                double y2 = Math.sin(-dLon) * Math.cos(lat1);
                double x2 = Math.cos(lat2) * Math.sin(lat1)
                        - Math.sin(lat2) * Math.cos(lat1) * Math.cos(-dLon);
                results[2] = (float) ((Math.toDegrees(Math.atan2(y2, x2)) + 180.0) % 360.0);
                if (results[2] > 180f) {
                    results[2] -= 360f;
                }
            }
        }
    }

    public float distanceTo(Location dest) {
        float[] results = new float[1];
        distanceBetween(latitude, longitude, dest.latitude, dest.longitude, results);
        return results[0];
    }

    public float bearingTo(Location dest) {
        float[] results = new float[2];
        distanceBetween(latitude, longitude, dest.latitude, dest.longitude, results);
        return results[1];
    }

    public String getProvider() { return provider; }
    public void setProvider(String provider) { this.provider = provider; }
    public long getTime() { return time; }
    public void setTime(long time) { this.time = time; }
    public long getElapsedRealtimeNanos() { return elapsedNanos; }
    public void setElapsedRealtimeNanos(long time) { this.elapsedNanos = time; }
    public double getLatitude() { return latitude; }
    public void setLatitude(double latitude) { this.latitude = latitude; }
    public double getLongitude() { return longitude; }
    public void setLongitude(double longitude) { this.longitude = longitude; }
    public boolean hasAltitude() { return hasAltitude; }
    public double getAltitude() { return altitude; }
    public void setAltitude(double altitude) { this.altitude = altitude; hasAltitude = true; }
    public void removeAltitude() { altitude = 0; hasAltitude = false; }
    public boolean hasSpeed() { return hasSpeed; }
    public float getSpeed() { return speed; }
    public void setSpeed(float speed) { this.speed = speed; hasSpeed = true; }
    public void removeSpeed() { speed = 0; hasSpeed = false; }
    public boolean hasBearing() { return hasBearing; }
    public float getBearing() { return bearing; }
    public void setBearing(float bearing) { this.bearing = bearing; hasBearing = true; }
    public void removeBearing() { bearing = 0; hasBearing = false; }
    public boolean hasAccuracy() { return hasAccuracy; }
    public float getAccuracy() { return accuracy; }
    public void setAccuracy(float accuracy) { this.accuracy = accuracy; hasAccuracy = true; }
    public void removeAccuracy() { accuracy = 0; hasAccuracy = false; }
    public boolean isFromMockProvider() { return false; }
    public Bundle getExtras() { return extras; }
    public void setExtras(Bundle extras) { this.extras = extras; }

    @Override
    public String toString() {
        return "Location[" + provider + " " + latitude + "," + longitude + "]";
    }

    public int describeContents() {
        return 0;
    }

    public void writeToParcel(Parcel parcel, int flags) {
    }
}
