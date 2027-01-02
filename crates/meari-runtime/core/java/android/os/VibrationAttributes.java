/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/** 진동을 무엇에 쓰는지. 기억만 한다. */
public final class VibrationAttributes {
    public static final int USAGE_UNKNOWN = 0;
    public static final int USAGE_ALARM = 17;
    public static final int USAGE_TOUCH = 18;
    public static final int USAGE_NOTIFICATION = 49;
    public static final int USAGE_MEDIA = 19;

    private final int usage;

    private VibrationAttributes(int usage) {
        this.usage = usage;
    }

    public static VibrationAttributes createForUsage(int usage) {
        return new VibrationAttributes(usage);
    }

    public int getUsage() {
        return usage;
    }
}
