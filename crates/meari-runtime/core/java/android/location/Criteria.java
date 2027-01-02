/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.location;

/** 어떤 위치 장치를 바라는지. 받기만 한다. */
public class Criteria {
    public static final int NO_REQUIREMENT = 0;
    public static final int POWER_LOW = 1;
    public static final int POWER_MEDIUM = 2;
    public static final int POWER_HIGH = 3;
    public static final int ACCURACY_FINE = 1;
    public static final int ACCURACY_COARSE = 2;
    public static final int ACCURACY_LOW = 1;
    public static final int ACCURACY_MEDIUM = 2;
    public static final int ACCURACY_HIGH = 3;

    public Criteria() {
    }

    public void setAccuracy(int accuracy) { }
    public void setHorizontalAccuracy(int accuracy) { }
    public void setVerticalAccuracy(int accuracy) { }
    public void setPowerRequirement(int level) { }
    public void setAltitudeRequired(boolean required) { }
    public void setBearingRequired(boolean required) { }
    public void setSpeedRequired(boolean required) { }
    public void setCostAllowed(boolean allowed) { }
}
