/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database;

import java.util.ArrayList;

/** 자료가 바뀌었음을 지켜보는 쪽들에 알린다. */
public class DataSetObservable {
    private final ArrayList<DataSetObserver> observers = new ArrayList<DataSetObserver>();

    public void registerObserver(DataSetObserver observer) {
        if (observer == null) {
            throw new IllegalArgumentException("The observer is null.");
        }
        if (!observers.contains(observer)) {
            observers.add(observer);
        }
    }

    public void unregisterObserver(DataSetObserver observer) {
        observers.remove(observer);
    }

    public void unregisterAll() {
        observers.clear();
    }

    public void notifyChanged() {
        for (int i = observers.size() - 1; i >= 0; i--) {
            observers.get(i).onChanged();
        }
    }

    public void notifyInvalidated() {
        for (int i = observers.size() - 1; i >= 0; i--) {
            observers.get(i).onInvalidated();
        }
    }
}
