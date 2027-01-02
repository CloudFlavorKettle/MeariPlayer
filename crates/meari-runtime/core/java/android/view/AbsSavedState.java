/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.os.Parcel;
import android.os.Parcelable;

/** 뷰가 저장해 두는 상태의 바탕. 부모 클래스가 저장한 것을 품는다. */
public abstract class AbsSavedState implements Parcelable {
    public static final AbsSavedState EMPTY_STATE = new AbsSavedState() {
    };
    public static final Parcelable.Creator<AbsSavedState> CREATOR =
            new Parcelable.Creator<AbsSavedState>() {
                public AbsSavedState createFromParcel(Parcel in) {
                    return EMPTY_STATE;
                }

                public AbsSavedState[] newArray(int size) {
                    return new AbsSavedState[size];
                }
            };

    private final Parcelable superState;

    private AbsSavedState() {
        superState = null;
    }

    protected AbsSavedState(Parcelable superState) {
        if (superState == null) {
            throw new IllegalArgumentException("superState must not be null");
        }
        this.superState = superState != EMPTY_STATE ? superState : null;
    }

    protected AbsSavedState(Parcel source) {
        this(source, null);
    }

    protected AbsSavedState(Parcel source, ClassLoader loader) {
        Parcelable read = source.readParcelable(loader);
        superState = read != null ? read : EMPTY_STATE;
    }

    public final Parcelable getSuperState() {
        return superState;
    }

    public int describeContents() {
        return 0;
    }

    public void writeToParcel(Parcel dest, int flags) {
        dest.writeParcelable(superState, flags);
    }
}
