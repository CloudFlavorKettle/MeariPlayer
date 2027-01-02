/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.database;

import android.net.Uri;
import android.os.Handler;

/**
 * 자료가 바뀐 것을 듣는 것. 메아리에는 바뀐 것을 알려 주는 쪽(ContentProvider, 기기 설정)이
 * 없어서 불리지 않는다.
 */
public abstract class ContentObserver {
    public ContentObserver(Handler handler) {
    }

    public boolean deliverSelfNotifications() {
        return false;
    }

    public void onChange(boolean selfChange) {
    }

    public void onChange(boolean selfChange, Uri uri) {
        onChange(selfChange);
    }

    public final void dispatchChange(boolean selfChange) {
        onChange(selfChange, null);
    }

    public final void dispatchChange(boolean selfChange, Uri uri) {
        onChange(selfChange, uri);
    }
}
