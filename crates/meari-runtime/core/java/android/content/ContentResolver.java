/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

import android.database.ContentObserver;
import android.database.Cursor;
import android.net.Uri;
import dev.meari.android.Host;
import java.io.FileNotFoundException;
import java.io.InputStream;
import java.io.OutputStream;
import java.util.ArrayList;

/**
 * 자료 창구(ContentProvider)에 묻는 곳. 메아리에는 다른 앱이 없어서, 앱이 매니페스트에 적어 둔
 * 자기 창구만 찾는다. 그 밖의 주소(연락처, 사진첩 등 안드로이드의 것)에는 폰에서 그 자료가
 * 없을 때처럼 답한다: 찾으면 null, 넣고 고치고 지우면 한 것이 없다, 열면 "없다".
 */
public class ContentResolver {
    public static final String SCHEME_CONTENT = "content";
    public static final String SCHEME_FILE = "file";
    public static final String SCHEME_ANDROID_RESOURCE = "android.resource";
    public static final String CURSOR_ITEM_BASE_TYPE = "vnd.android.cursor.item";
    public static final String CURSOR_DIR_BASE_TYPE = "vnd.android.cursor.dir";

    /** 앱의 창구들: 맡은 이름과 그 객체. 앱이 켜질 때(런타임이 부른다) 모두 만든다. */
    private static ArrayList<String> names;
    private static ArrayList<ContentProvider> providers;
    private static final ArrayList<Object[]> observers = new ArrayList<Object[]>();

    /**
     * 매니페스트의 창구들을 만들어 연다. 폰에서처럼 앱 객체를 만든 뒤, 앱의 onCreate보다 먼저
     * 런타임이 부른다. 창구 하나가 열리다 실패하면 폰에서는 앱이 멈추지만, 메아리는 알림을 남기고
     * 나머지를 연다 (메아리에 없는 것에 기대는 창구 하나 때문에 앱 전체가 안 켜지지 않게).
     */
    public static synchronized void startProviders() {
        if (names == null) {
            names = new ArrayList<String>();
            providers = new ArrayList<ContentProvider>();
            ArrayList<ContentProvider> made = new ArrayList<ContentProvider>();
            ArrayList<android.content.pm.ProviderInfo> infos =
                    new ArrayList<android.content.pm.ProviderInfo>();
            String[] listed = Host.providers();
            for (int i = 0; i + 3 < listed.length; i += 4) {
                Object one;
                try {
                    one = Host.newInstance(listed[i]);
                } catch (RuntimeException e) {
                    Host.notice("ContentProvider " + listed[i] + " (만들지 못했다: " + e + ")");
                    continue;
                }
                if (!(one instanceof ContentProvider)) {
                    continue;
                }
                ContentProvider provider = (ContentProvider) one;
                String[] parts = listed[i + 1].split(";");
                for (int j = 0; j < parts.length; j++) {
                    names.add(parts[j].trim());
                    providers.add(provider);
                }
                made.add(provider);
                infos.add(android.content.pm.PackageManager.providerInfo(listed[i]));
            }
            // 이름을 다 적어 둔 뒤에 연다: 창구가 열리면서 다른 창구에 물을 수 있다.
            for (int i = 0; i < made.size(); i++) {
                try {
                    made.get(i).attachInfo(Host.anyContext(), infos.get(i));
                } catch (RuntimeException e) {
                    Host.notice("ContentProvider " + infos.get(i).name + " (열다가 실패: " + e + ")");
                }
            }
        }
    }

    private static synchronized ContentProvider find(Uri uri) {
        startProviders();
        String authority = uri == null ? null : uri.getAuthority();
        for (int i = 0; authority != null && i < names.size(); i++) {
            if (names.get(i).equals(authority)) {
                return providers.get(i);
            }
        }
        Host.notice("ContentResolver (앱의 것이 아닌 자료: " + authority + ")");
        return null;
    }

    public final Cursor query(Uri uri, String[] projection, String selection,
            String[] selectionArgs, String sortOrder) {
        ContentProvider provider = find(uri);
        return provider == null ? null
                : provider.query(uri, projection, selection, selectionArgs, sortOrder);
    }

    public final Cursor query(Uri uri, String[] projection, String selection,
            String[] selectionArgs, String sortOrder,
            android.os.CancellationSignal cancellationSignal) {
        return query(uri, projection, selection, selectionArgs, sortOrder);
    }

    public final Uri insert(Uri uri, ContentValues values) {
        ContentProvider provider = find(uri);
        return provider == null ? null : provider.insert(uri, values);
    }

    public final int bulkInsert(Uri uri, ContentValues[] values) {
        ContentProvider provider = find(uri);
        return provider == null ? 0 : provider.bulkInsert(uri, values);
    }

    public final int delete(Uri uri, String where, String[] selectionArgs) {
        ContentProvider provider = find(uri);
        return provider == null ? 0 : provider.delete(uri, where, selectionArgs);
    }

    public final int update(Uri uri, ContentValues values, String where,
            String[] selectionArgs) {
        ContentProvider provider = find(uri);
        return provider == null ? 0 : provider.update(uri, values, where, selectionArgs);
    }

    public final android.os.Bundle call(Uri uri, String method, String arg,
            android.os.Bundle extras) {
        ContentProvider provider = find(uri);
        return provider == null ? null : provider.call(method, arg, extras);
    }

    public String getType(Uri uri) {
        ContentProvider provider = find(uri);
        return provider == null ? null : provider.getType(uri);
    }

    public InputStream openInputStream(Uri uri) throws FileNotFoundException {
        if (uri != null && SCHEME_FILE.equals(uri.getScheme())) {
            return new java.io.FileInputStream(uri.getPath());
        }
        Host.notice("ContentResolver.openInputStream (다른 앱의 자료는 없음)");
        throw new FileNotFoundException("No content provider: " + uri);
    }

    public OutputStream openOutputStream(Uri uri) throws FileNotFoundException {
        if (uri != null && SCHEME_FILE.equals(uri.getScheme())) {
            return new java.io.FileOutputStream(uri.getPath());
        }
        Host.notice("ContentResolver.openOutputStream (다른 앱의 자료는 없음)");
        throw new FileNotFoundException("No content provider: " + uri);
    }

    public OutputStream openOutputStream(Uri uri, String mode) throws FileNotFoundException {
        return openOutputStream(uri);
    }

    public void takePersistableUriPermission(Uri uri, int modeFlags) {
    }

    public void releasePersistableUriPermission(Uri uri, int modeFlags) {
    }

    /** 자료가 바뀌면 알려 달라는 말. 앱이 notifyChange를 부를 때 알린다. */
    public final void registerContentObserver(Uri uri, boolean notifyForDescendants,
            ContentObserver observer) {
        synchronized (observers) {
            observers.add(new Object[] {uri, Boolean.valueOf(notifyForDescendants), observer});
        }
    }

    public final void unregisterContentObserver(ContentObserver observer) {
        synchronized (observers) {
            for (int i = observers.size() - 1; i >= 0; i--) {
                if (observers.get(i)[2] == observer) {
                    observers.remove(i);
                }
            }
        }
    }

    public void notifyChange(Uri uri, ContentObserver observer) {
        if (uri == null) {
            return;
        }
        Object[][] copy;
        synchronized (observers) {
            copy = observers.toArray(new Object[observers.size()][]);
        }
        String changed = uri.toString();
        for (int i = 0; i < copy.length; i++) {
            String watched = String.valueOf(copy[i][0]);
            boolean below = ((Boolean) copy[i][1]).booleanValue();
            // 지켜보는 주소 자신이거나, 그 아래이거나(아래도 보겠다고 했을 때), 그 위가 바뀌었을 때.
            if (changed.equals(watched) || (below && changed.startsWith(watched))
                    || watched.startsWith(changed)) {
                ContentObserver target = (ContentObserver) copy[i][2];
                if (target != observer || target.deliverSelfNotifications()) {
                    target.dispatchChange(target == observer, uri);
                }
            }
        }
    }

    public void notifyChange(Uri uri, ContentObserver observer, boolean syncToNetwork) {
        notifyChange(uri, observer);
    }

    public void notifyChange(Uri uri, ContentObserver observer, int flags) {
        notifyChange(uri, observer);
    }
}
