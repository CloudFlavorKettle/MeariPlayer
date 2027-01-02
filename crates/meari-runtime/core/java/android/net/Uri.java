/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.net;

/** 주소 하나 (예: http://example.com/, file:///…). 글자 그대로 들고만 있는다. */
public final class Uri implements Comparable<Uri>, android.os.Parcelable {
    public static final Uri EMPTY = new Uri("");

    private final String text;

    private Uri(String text) {
        this.text = text;
    }

    public static Uri parse(String text) {
        if (text == null) {
            throw new NullPointerException("uriString");
        }
        return new Uri(text);
    }

    public static Uri fromFile(java.io.File file) {
        return new Uri("file://" + file.getAbsolutePath());
    }

    /** 주소의 맨 앞, ':' 앞부분 (http, file 등). 없으면 null. */
    public String getScheme() {
        int colon = text.indexOf(':');
        return colon < 0 ? null : text.substring(0, colon);
    }

    /** 주소에서 '//기기이름' 뒤의 경로. */
    public String getPath() {
        int colon = text.indexOf(':');
        String rest = colon < 0 ? text : text.substring(colon + 1);
        if (rest.startsWith("//")) {
            int slash = rest.indexOf('/', 2);
            rest = slash < 0 ? "" : rest.substring(slash);
        }
        int end = rest.length();
        int query = rest.indexOf('?');
        if (query >= 0) {
            end = query;
        }
        int fragment = rest.indexOf('#');
        if (fragment >= 0 && fragment < end) {
            end = fragment;
        }
        return rest.substring(0, end);
    }

    public String getLastPathSegment() {
        String path = getPath();
        int slash = path.lastIndexOf('/');
        String last = slash < 0 ? path : path.substring(slash + 1);
        return last.length() == 0 ? null : last;
    }

    @Override
    public int compareTo(Uri other) {
        return text.compareTo(other.text);
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Uri && text.equals(((Uri) other).text);
    }

    @Override
    public int hashCode() {
        return text.hashCode();
    }

    @Override
    public String toString() {
        return text;
    }

    public int describeContents() {
        return 0;
    }

    public void writeToParcel(android.os.Parcel dest, int flags) {
        dest.writeValue(this);
    }
}
