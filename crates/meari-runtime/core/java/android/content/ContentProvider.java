/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

import android.database.Cursor;
import android.net.Uri;
import android.os.Bundle;

/**
 * 앱이 자료를 내주는 창구. 메아리에서는 앱이 자기 창구에 묻는 것만 된다 (다른 앱은 없다):
 * ContentResolver가 주소의 이름(authority)이 맞는 창구를 찾아 그 메서드를 바로 부른다.
 */
public abstract class ContentProvider implements ComponentCallbacks {
    private Context context;

    public abstract boolean onCreate();

    public abstract Cursor query(Uri uri, String[] projection, String selection,
            String[] selectionArgs, String sortOrder);

    public abstract String getType(Uri uri);

    public abstract Uri insert(Uri uri, ContentValues values);

    public abstract int delete(Uri uri, String selection, String[] selectionArgs);

    public abstract int update(Uri uri, ContentValues values, String selection,
            String[] selectionArgs);

    public Cursor query(Uri uri, String[] projection, String selection, String[] selectionArgs,
            String sortOrder, android.os.CancellationSignal cancellationSignal) {
        return query(uri, projection, selection, selectionArgs, sortOrder);
    }

    public int bulkInsert(Uri uri, ContentValues[] values) {
        for (int i = 0; i < values.length; i++) {
            insert(uri, values[i]);
        }
        return values.length;
    }

    public Bundle call(String method, String arg, Bundle extras) {
        return null;
    }

    public String[] getStreamTypes(Uri uri, String mimeTypeFilter) {
        return null;
    }

    public final Context getContext() {
        return context;
    }

    public void attachInfo(Context context, android.content.pm.ProviderInfo info) {
        if (this.context == null) {
            this.context = context;
            onCreate();
        }
    }

    public void onConfigurationChanged(android.content.res.Configuration newConfig) {
    }

    public void onLowMemory() {
    }

    public void onTrimMemory(int level) {
    }

    public void shutdown() {
    }
}
