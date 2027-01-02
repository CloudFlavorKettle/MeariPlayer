/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/**
 * 꾸러미(Parcel)에 적어 다른 곳으로 보낼 수 있는 것. 메아리에서는 앱이 한 프로그램 안에서만 돌아서
 * Bundle과 Intent가 이런 객체를 적지 않고 그대로 쥔다: 꺼내면 넣은 바로 그 객체가 나온다
 * (폰에서는 화면을 넘어가면 베낀 것이 나온다).
 */
public interface Parcelable {
    int PARCELABLE_WRITE_RETURN_VALUE = 1;
    int CONTENTS_FILE_DESCRIPTOR = 1;

    int describeContents();

    void writeToParcel(Parcel dest, int flags);

    interface Creator<T> {
        T createFromParcel(Parcel source);

        T[] newArray(int size);
    }

    interface ClassLoaderCreator<T> extends Creator<T> {
        T createFromParcel(Parcel source, ClassLoader loader);
    }
}
