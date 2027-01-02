/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.service.notification;

import android.app.Notification;

/** 떠 있는 알림 하나와 그것을 띄운 앱. */
public class StatusBarNotification {
    private final String pkg;
    private final int id;
    private final String tag;
    private final Notification notification;
    private final long postTime;

    public StatusBarNotification(String pkg, int id, String tag, Notification notification,
            long postTime) {
        this.pkg = pkg;
        this.id = id;
        this.tag = tag;
        this.notification = notification;
        this.postTime = postTime;
    }

    public String getPackageName() {
        return pkg;
    }

    public int getId() {
        return id;
    }

    public String getTag() {
        return tag;
    }

    public String getKey() {
        return pkg + "|" + id + "|" + tag;
    }

    public Notification getNotification() {
        return notification;
    }

    public long getPostTime() {
        return postTime;
    }

    public boolean isOngoing() {
        return false;
    }

    public boolean isClearable() {
        return true;
    }
}
