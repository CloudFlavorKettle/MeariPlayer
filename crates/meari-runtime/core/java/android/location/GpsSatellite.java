/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.location;

/** 위성 하나. 메아리에서는 만들어지지 않는다. */
public final class GpsSatellite {
    GpsSatellite() {
    }

    public int getPrn() {
        return 0;
    }

    public float getSnr() {
        return 0;
    }

    public float getElevation() {
        return 0;
    }

    public float getAzimuth() {
        return 0;
    }

    public boolean hasEphemeris() {
        return false;
    }

    public boolean hasAlmanac() {
        return false;
    }

    public boolean usedInFix() {
        return false;
    }
}
