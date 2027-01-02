/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database;

import java.util.ArrayList;

/** 자료가 바뀌었음을 지켜보는 쪽들에 알린다. */
public class DataSetObservable extends Observable<DataSetObserver> {
    // 폰과 달리 두 번 맡기거나 맡기지 않은 것을 빼도 오류로 치지 않는다 (메아리의 목록 부품이
    // 그렇게 쓴다).
    @Override
    public void registerObserver(DataSetObserver observer) {
        if (observer == null) {
            throw new IllegalArgumentException("The observer is null.");
        }
        if (!mObservers.contains(observer)) {
            mObservers.add(observer);
        }
    }

    @Override
    public void unregisterObserver(DataSetObserver observer) {
        mObservers.remove(observer);
    }

    public void notifyChanged() {
        synchronized (mObservers) {
            for (int i = mObservers.size() - 1; i >= 0; i--) {
                mObservers.get(i).onChanged();
            }
        }
    }

    public void notifyInvalidated() {
        synchronized (mObservers) {
            for (int i = mObservers.size() - 1; i >= 0; i--) {
                mObservers.get(i).onInvalidated();
            }
        }
    }
}
