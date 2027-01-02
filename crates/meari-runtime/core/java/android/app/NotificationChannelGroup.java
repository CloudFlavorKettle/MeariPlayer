/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.os.Parcel;
import android.os.Parcelable;
import java.util.ArrayList;
import java.util.List;

/** 알림 채널의 묶음. 이름만 담는다. */
public final class NotificationChannelGroup implements Parcelable {
    private final String id;
    private CharSequence name;
    private String description;
    private boolean blocked;

    public NotificationChannelGroup(String id, CharSequence name) {
        this.id = id;
        this.name = name;
    }

    public String getId() { return id; }
    public CharSequence getName() { return name; }
    public String getDescription() { return description; }
    public void setDescription(String description) { this.description = description; }
    public boolean isBlocked() { return blocked; }

    public List<NotificationChannel> getChannels() {
        return new ArrayList<NotificationChannel>();
    }

    public int describeContents() {
        return 0;
    }

    public void writeToParcel(Parcel dest, int flags) {
    }
}
