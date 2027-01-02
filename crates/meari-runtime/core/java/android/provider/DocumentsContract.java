/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.provider;

import android.content.Context;
import android.net.Uri;
import java.util.List;

/**
 * 폰의 "파일 고르기"가 내주는 문서 주소를 다루는 것. 메아리에는 문서를 내주는 다른 앱이 없어서
 * 주소를 만들고 풀어 보는 일만 한다.
 */
public final class DocumentsContract {
    public static final String EXTRA_INITIAL_URI = "android.provider.extra.INITIAL_URI";
    public static final String PROVIDER_INTERFACE = "android.content.action.DOCUMENTS_PROVIDER";

    private DocumentsContract() {
    }

    // 문서 주소 만들기: 주소의 모양만 만든다 (메아리에는 문서를 내주는 다른 앱이 없다).
    private static android.net.Uri build(String authority, String... path) {
        android.net.Uri.Builder builder = new android.net.Uri.Builder().scheme("content")
                .authority(authority);
        for (int i = 0; i < path.length; i++) {
            builder.appendPath(path[i]);
        }
        return builder.build();
    }

    public static android.net.Uri buildRootsUri(String authority) {
        return build(authority, "root");
    }

    public static android.net.Uri buildRootUri(String authority, String rootId) {
        return build(authority, "root", rootId);
    }

    public static android.net.Uri buildRecentDocumentsUri(String authority, String rootId) {
        return build(authority, "root", rootId, "recent");
    }

    public static android.net.Uri buildChildDocumentsUri(String authority, String parentDocumentId) {
        return build(authority, "document", parentDocumentId, "children");
    }

    public static android.net.Uri buildSearchDocumentsUri(String authority, String rootId, String query) {
        return build(authority, "root", rootId, "search").buildUpon()
                .appendQueryParameter("query", query).build();
    }

    public static final class Document {
        public static final String COLUMN_DOCUMENT_ID = "document_id";
        public static final String COLUMN_MIME_TYPE = "mime_type";
        public static final String COLUMN_DISPLAY_NAME = "_display_name";
        public static final String COLUMN_SUMMARY = "summary";
        public static final String COLUMN_LAST_MODIFIED = "last_modified";
        public static final String COLUMN_ICON = "icon";
        public static final String COLUMN_FLAGS = "flags";
        public static final String COLUMN_SIZE = "_size";
        public static final String MIME_TYPE_DIR = "vnd.android.document/directory";
        public static final int FLAG_SUPPORTS_THUMBNAIL = 1;
        public static final int FLAG_SUPPORTS_WRITE = 1 << 1;
        public static final int FLAG_SUPPORTS_DELETE = 1 << 2;
        public static final int FLAG_DIR_SUPPORTS_CREATE = 1 << 3;
        public static final int FLAG_SUPPORTS_RENAME = 1 << 6;

        private Document() {
        }
    }

    public static boolean isDocumentUri(Context context, Uri uri) {
        if (uri == null || !"content".equals(uri.getScheme())) {
            return false;
        }
        List<String> paths = uri.getPathSegments();
        return (paths.size() == 2 && "document".equals(paths.get(0)))
                || (paths.size() == 4 && "tree".equals(paths.get(0))
                        && "document".equals(paths.get(2)));
    }

    public static boolean isTreeUri(Uri uri) {
        List<String> paths = uri.getPathSegments();
        return paths.size() >= 2 && "tree".equals(paths.get(0));
    }

    public static String getDocumentId(Uri documentUri) {
        List<String> paths = documentUri.getPathSegments();
        if (paths.size() >= 2 && "document".equals(paths.get(0))) {
            return paths.get(1);
        }
        if (paths.size() >= 4 && "tree".equals(paths.get(0)) && "document".equals(paths.get(2))) {
            return paths.get(3);
        }
        throw new IllegalArgumentException("Invalid URI: " + documentUri);
    }

    public static String getTreeDocumentId(Uri documentUri) {
        List<String> paths = documentUri.getPathSegments();
        if (paths.size() >= 2 && "tree".equals(paths.get(0))) {
            return paths.get(1);
        }
        throw new IllegalArgumentException("Invalid URI: " + documentUri);
    }

    public static Uri buildDocumentUri(String authority, String documentId) {
        return new Uri.Builder().scheme("content").authority(authority).appendPath("document")
                .appendPath(documentId).build();
    }

    public static Uri buildTreeDocumentUri(String authority, String documentId) {
        return new Uri.Builder().scheme("content").authority(authority).appendPath("tree")
                .appendPath(documentId).build();
    }

    public static Uri buildDocumentUriUsingTree(Uri treeUri, String documentId) {
        return new Uri.Builder().scheme("content").authority(treeUri.getAuthority())
                .appendPath("tree").appendPath(getTreeDocumentId(treeUri)).appendPath("document")
                .appendPath(documentId).build();
    }

    public static Uri buildChildDocumentsUriUsingTree(Uri treeUri, String parentDocumentId) {
        return new Uri.Builder().scheme("content").authority(treeUri.getAuthority())
                .appendPath("tree").appendPath(getTreeDocumentId(treeUri)).appendPath("document")
                .appendPath(parentDocumentId).appendPath("children").build();
    }
}
