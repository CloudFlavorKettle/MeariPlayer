/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/** 이름으로 값을 넣고 꺼내는 꾸러미. 하는 일은 BaseBundle에 있다. */
public final class Bundle extends BaseBundle implements Parcelable, Cloneable {
    public static final Bundle EMPTY = new Bundle();

    public Bundle() {
    }

    /** 담을 개수를 미리 알려 주는 꼴: 개수는 쓰지 않는다. */
    public Bundle(int capacity) {
    }

    public Bundle(ClassLoader loader) {
    }

    public Bundle(Bundle other) {
        map.putAll(other.map);
    }

    public Bundle(PersistableBundle other) {
        map.putAll(other.map);
    }

    public Object clone() {
        return new Bundle(this);
    }

    public Bundle deepCopy() {
        return new Bundle(this);
    }

    public void setClassLoader(ClassLoader loader) {
    }

    public ClassLoader getClassLoader() {
        return Bundle.class.getClassLoader();
    }

    public int describeContents() {
        return 0;
    }

    public void writeToParcel(Parcel dest, int flags) {
        dest.writeBundle(this);
    }
}
