/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.media.AudioAttributes;
import android.net.Uri;

/** 알림의 갈래. 메아리는 갈래별 설정을 따로 두지 않아서 적은 값을 기억만 한다. */
public final class NotificationChannel {
    public static final String DEFAULT_CHANNEL_ID = "miscellaneous";

    private final String id;
    private CharSequence name;
    private String description;
    private int importance;
    private String group;
    private boolean lights;
    private boolean vibration;
    private boolean badge = true;
    private int lightColor;
    private int lockscreen;
    private long[] pattern;
    private Uri sound;
    private boolean bypassDnd;

    public NotificationChannel(String id, CharSequence name, int importance) {
        this.id = id;
        this.name = name;
        this.importance = importance;
    }

    public String getId() {
        return id;
    }

    public CharSequence getName() {
        return name;
    }

    public void setName(CharSequence name) {
        this.name = name;
    }

    public String getDescription() {
        return description;
    }

    public void setDescription(String description) {
        this.description = description;
    }

    public int getImportance() {
        return importance;
    }

    public void setImportance(int importance) {
        this.importance = importance;
    }

    public String getGroup() {
        return group;
    }

    public void setGroup(String groupId) {
        group = groupId;
    }

    public void enableLights(boolean lights) {
        this.lights = lights;
    }

    public boolean shouldShowLights() {
        return lights;
    }

    public void setLightColor(int argb) {
        lightColor = argb;
    }

    public int getLightColor() {
        return lightColor;
    }

    public void enableVibration(boolean vibration) {
        this.vibration = vibration;
    }

    public boolean shouldVibrate() {
        return vibration;
    }

    public void setVibrationPattern(long[] vibrationPattern) {
        pattern = vibrationPattern;
        vibration = vibrationPattern != null && vibrationPattern.length > 0;
    }

    public long[] getVibrationPattern() {
        return pattern;
    }

    public void setSound(Uri sound, AudioAttributes audioAttributes) {
        this.sound = sound;
    }

    public Uri getSound() {
        return sound;
    }

    public void setShowBadge(boolean showBadge) {
        badge = showBadge;
    }

    public boolean canShowBadge() {
        return badge;
    }

    public void setLockscreenVisibility(int lockscreenVisibility) {
        lockscreen = lockscreenVisibility;
    }

    public int getLockscreenVisibility() {
        return lockscreen;
    }

    public void setBypassDnd(boolean bypassDnd) {
        this.bypassDnd = bypassDnd;
    }

    public boolean canBypassDnd() {
        return bypassDnd;
    }
}
