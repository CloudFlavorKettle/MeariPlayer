/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.hardware;

/**
 * 지구 자기장의 어림값. 메아리에는 자기장 모형이 없다: 나침반의 북쪽과 진짜 북쪽이 같다고
 * (편각 0) 답한다.
 */
public class GeomagneticField {
    public GeomagneticField(float gdLatitudeDeg, float gdLongitudeDeg, float altitudeMeters,
            long timeMillis) {
        dev.meari.android.Host.notice("GeomagneticField (자기장 모형 없음: 편각 0)");
    }

    public float getX() {
        return 0f;
    }

    public float getY() {
        return 0f;
    }

    public float getZ() {
        return 0f;
    }

    public float getDeclination() {
        return 0f;
    }

    public float getInclination() {
        return 0f;
    }

    public float getHorizontalStrength() {
        return 0f;
    }

    public float getFieldStrength() {
        return 0f;
    }
}
