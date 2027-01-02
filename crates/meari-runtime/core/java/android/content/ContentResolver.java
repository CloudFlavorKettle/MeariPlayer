/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

import android.net.Uri;
import dev.meari.android.Host;
import java.io.FileNotFoundException;
import java.io.InputStream;
import java.io.OutputStream;

/**
 * 다른 앱이 내주는 자료를 읽고 쓰는 곳. 메아리에는 다른 앱이 없어서, 무엇을 열라고 하든
 * 폰에서 그 자료가 없을 때처럼 "없다"고 답한다.
 */
public class ContentResolver {
    public InputStream openInputStream(Uri uri) throws FileNotFoundException {
        Host.notice("ContentResolver.openInputStream (다른 앱의 자료는 없음)");
        throw new FileNotFoundException("No content provider: " + uri);
    }

    public OutputStream openOutputStream(Uri uri) throws FileNotFoundException {
        Host.notice("ContentResolver.openOutputStream (다른 앱의 자료는 없음)");
        throw new FileNotFoundException("No content provider: " + uri);
    }

    public OutputStream openOutputStream(Uri uri, String mode) throws FileNotFoundException {
        return openOutputStream(uri);
    }

    public String getType(Uri uri) {
        return null;
    }

    public void takePersistableUriPermission(Uri uri, int modeFlags) {
    }

    /** 자료가 바뀐 것을 알려 달라는 말: 알려 줄 쪽이 없어서 받기만 한다. */
    public final void registerContentObserver(Uri uri, boolean notifyForDescendants,
            android.database.ContentObserver observer) {
        Host.notice("ContentResolver.registerContentObserver (알려 줄 쪽이 없다)");
    }

    public final void unregisterContentObserver(android.database.ContentObserver observer) {
    }

    public void notifyChange(Uri uri, android.database.ContentObserver observer) {
    }
}
