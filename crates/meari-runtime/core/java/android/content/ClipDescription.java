/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

/** 클립보드에 든 것의 설명: 이름표와 내용의 종류(MIME)들. */
public class ClipDescription {
    public static final String MIMETYPE_TEXT_PLAIN = "text/plain";
    public static final String MIMETYPE_TEXT_HTML = "text/html";
    public static final String MIMETYPE_TEXT_URILIST = "text/uri-list";
    public static final String MIMETYPE_TEXT_INTENT = "text/vnd.android.intent";

    private final CharSequence label;
    private final String[] mimeTypes;

    public ClipDescription(CharSequence label, String[] mimeTypes) {
        if (mimeTypes == null) {
            throw new NullPointerException("mimeTypes is null");
        }
        this.label = label;
        this.mimeTypes = mimeTypes;
    }

    public ClipDescription(ClipDescription other) {
        this(other.label, other.mimeTypes);
    }

    public CharSequence getLabel() {
        return label;
    }

    /** 두 종류가 같은가. 한쪽의 "*" 자리는 무엇과도 맞는다 ("text/*" 등). */
    public static boolean compareMimeTypes(String concrete, String desired) {
        if (desired.equals("*/*") || desired.equals(concrete)) {
            return true;
        }
        int slash = desired.indexOf('/');
        return slash >= 0
                && desired.endsWith("/*")
                && concrete.regionMatches(0, desired, 0, slash + 1);
    }

    public boolean hasMimeType(String mimeType) {
        for (int i = 0; i < mimeTypes.length; i++) {
            if (compareMimeTypes(mimeTypes[i], mimeType)) {
                return true;
            }
        }
        return false;
    }

    public String[] filterMimeTypes(String mimeType) {
        java.util.ArrayList<String> found = new java.util.ArrayList<String>();
        for (int i = 0; i < mimeTypes.length; i++) {
            if (compareMimeTypes(mimeTypes[i], mimeType)) {
                found.add(mimeTypes[i]);
            }
        }
        return found.isEmpty() ? null : found.toArray(new String[found.size()]);
    }

    public int getMimeTypeCount() {
        return mimeTypes.length;
    }

    public String getMimeType(int index) {
        return mimeTypes[index];
    }
}
