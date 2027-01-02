/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

import java.util.UUID;

/** 꾸러미에 담을 수 있는 고유 번호. */
public final class ParcelUuid implements Parcelable {
    private final UUID uuid;

    public ParcelUuid(UUID uuid) {
        this.uuid = uuid;
    }

    public static ParcelUuid fromString(String uuid) {
        return new ParcelUuid(UUID.fromString(uuid));
    }

    public UUID getUuid() {
        return uuid;
    }

    @Override
    public String toString() {
        return uuid.toString();
    }

    @Override
    public int hashCode() {
        return uuid.hashCode();
    }

    @Override
    public boolean equals(Object object) {
        return object instanceof ParcelUuid && uuid.equals(((ParcelUuid) object).uuid);
    }

    @Override
    public int describeContents() {
        return 0;
    }

    @Override
    public void writeToParcel(Parcel dest, int flags) {
        dest.writeString(uuid.toString());
    }

    public static final Parcelable.Creator<ParcelUuid> CREATOR =
            new Parcelable.Creator<ParcelUuid>() {
                @Override
                public ParcelUuid createFromParcel(Parcel source) {
                    return fromString(source.readString());
                }

                @Override
                public ParcelUuid[] newArray(int size) {
                    return new ParcelUuid[size];
                }
            };
}
