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

    /** 주소의 '//' 뒤, 다음 '/' 앞 (기기 이름과 포트). 없으면 null. */
    public String getAuthority() {
        int colon = text.indexOf(':');
        String rest = colon < 0 ? text : text.substring(colon + 1);
        if (!rest.startsWith("//")) {
            return null;
        }
        int end = rest.length();
        for (int i = 2; i < rest.length(); i++) {
            char c = rest.charAt(i);
            if (c == '/' || c == '?' || c == '#') {
                end = i;
                break;
            }
        }
        return rest.substring(2, end);
    }

    /** 기기 이름 (사용자 이름과 포트는 뺀다). 없으면 null. */
    public String getHost() {
        String authority = getAuthority();
        if (authority == null) {
            return null;
        }
        int at = authority.lastIndexOf('@');
        String host = at < 0 ? authority : authority.substring(at + 1);
        int colon = host.lastIndexOf(':');
        return colon < 0 ? host : host.substring(0, colon);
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

    /** 주소 끝에 경로 조각 하나를 붙인다. */
    public static Uri withAppendedPath(Uri base, String pathSegment) {
        String text = base.toString();
        String query = "";
        int mark = text.indexOf('?');
        if (mark >= 0) {
            query = text.substring(mark);
            text = text.substring(0, mark);
        }
        if (!text.endsWith("/")) {
            text += "/";
        }
        return parse(text + pathSegment + query);
    }

    /** 이 주소를 고쳐 새 주소를 짓는 것. */
    /** 물음표 뒤, '#' 앞 (적힌 그대로). 없으면 null. */
    public String getEncodedQuery() {
        int hash = text.indexOf('#');
        String body = hash < 0 ? text : text.substring(0, hash);
        int mark = body.indexOf('?');
        return mark < 0 ? null : body.substring(mark + 1);
    }

    public String getQuery() {
        String query = getEncodedQuery();
        return query == null ? null : decode(query);
    }

    /** '#' 뒤 (적힌 그대로). 없으면 null. */
    public String getEncodedFragment() {
        int hash = text.indexOf('#');
        return hash < 0 ? null : text.substring(hash + 1);
    }

    public String getFragment() {
        String fragment = getEncodedFragment();
        return fragment == null ? null : decode(fragment);
    }

    public String getEncodedAuthority() {
        return getAuthority();
    }

    /** 포트 번호. 적혀 있지 않으면 -1. */
    public int getPort() {
        String authority = getAuthority();
        if (authority == null) {
            return -1;
        }
        int at = authority.lastIndexOf('@');
        String host = at < 0 ? authority : authority.substring(at + 1);
        int colon = host.lastIndexOf(':');
        if (colon < 0) {
            return -1;
        }
        try {
            return Integer.parseInt(host.substring(colon + 1));
        } catch (NumberFormatException e) {
            return -1;
        }
    }

    public String getUserInfo() {
        String authority = getAuthority();
        int at = authority == null ? -1 : authority.lastIndexOf('@');
        return at < 0 ? null : decode(authority.substring(0, at));
    }

    public String getEncodedUserInfo() {
        String authority = getAuthority();
        int at = authority == null ? -1 : authority.lastIndexOf('@');
        return at < 0 ? null : authority.substring(0, at);
    }

    /** ':' 뒤, '#' 앞. */
    public String getEncodedSchemeSpecificPart() {
        int colon = text.indexOf(':');
        String rest = colon < 0 ? text : text.substring(colon + 1);
        int hash = rest.indexOf('#');
        return hash < 0 ? rest : rest.substring(0, hash);
    }

    public String getSchemeSpecificPart() {
        return decode(getEncodedSchemeSpecificPart());
    }

    public boolean isAbsolute() {
        return getScheme() != null;
    }

    public boolean isRelative() {
        return getScheme() == null;
    }

    /** "mailto:이름" 처럼 ':' 뒤가 '/'로 시작하지 않는 주소는 계층이 없다. */
    public boolean isHierarchical() {
        int colon = text.indexOf(':');
        if (colon < 0) {
            return true;
        }
        return text.length() == colon + 1 || text.charAt(colon + 1) == '/';
    }

    public boolean isOpaque() {
        return !isHierarchical();
    }

    public Uri normalizeScheme() {
        String scheme = getScheme();
        if (scheme == null || scheme.equals(scheme.toLowerCase())) {
            return this;
        }
        return new Uri(scheme.toLowerCase() + text.substring(scheme.length()));
    }

    // ---- 물음표 뒤의 "이름=값" 들 ----

    private static String unescape(String text) {
        return decode(text.replace('+', ' '));
    }

    /** 그 이름의 값들 (없으면 빈 목록). */
    public java.util.List<String> getQueryParameters(String key) {
        if (key == null) {
            throw new NullPointerException("key");
        }
        java.util.ArrayList<String> values = new java.util.ArrayList<String>();
        String query = getEncodedQuery();
        if (query == null) {
            return values;
        }
        String[] parts = query.split("&");
        for (int i = 0; i < parts.length; i++) {
            int eq = parts[i].indexOf('=');
            String name = eq < 0 ? parts[i] : parts[i].substring(0, eq);
            if (unescape(name).equals(key)) {
                values.add(eq < 0 ? "" : unescape(parts[i].substring(eq + 1)));
            }
        }
        return values;
    }

    public String getQueryParameter(String key) {
        java.util.List<String> values = getQueryParameters(key);
        return values.isEmpty() ? null : values.get(0);
    }

    public java.util.Set<String> getQueryParameterNames() {
        java.util.LinkedHashSet<String> names = new java.util.LinkedHashSet<String>();
        String query = getEncodedQuery();
        if (query != null && query.length() > 0) {
            String[] parts = query.split("&");
            for (int i = 0; i < parts.length; i++) {
                int eq = parts[i].indexOf('=');
                names.add(unescape(eq < 0 ? parts[i] : parts[i].substring(0, eq)));
            }
        }
        return names;
    }

    public boolean getBooleanQueryParameter(String key, boolean defaultValue) {
        String flag = getQueryParameter(key);
        if (flag == null) {
            return defaultValue;
        }
        flag = flag.toLowerCase();
        return !"false".equals(flag) && !"0".equals(flag);
    }

    public Builder buildUpon() {
        return new Builder(text);
    }

    /**
     * 주소를 조각조각 지어 가는 것. 메아리의 Uri는 글 하나라서, 조각들을 차례로 이어 붙인다:
     * 폰처럼 글자를 %XX로 바꾸는 것은 물음 부분(query)의 이름과 값에만 한다.
     */
    public static final class Builder {
        private String scheme;
        private String authority;
        private StringBuilder path = new StringBuilder();
        private StringBuilder query = new StringBuilder();
        private String fragment;

        public Builder() {
        }

        Builder(String text) {
            int hash = text.indexOf('#');
            if (hash >= 0) {
                fragment = text.substring(hash + 1);
                text = text.substring(0, hash);
            }
            int mark = text.indexOf('?');
            if (mark >= 0) {
                query.append(text.substring(mark + 1));
                text = text.substring(0, mark);
            }
            int colon = text.indexOf(':');
            if (colon >= 0) {
                scheme = text.substring(0, colon);
                text = text.substring(colon + 1);
            }
            if (text.startsWith("//")) {
                int slash = text.indexOf('/', 2);
                authority = slash < 0 ? text.substring(2) : text.substring(2, slash);
                text = slash < 0 ? "" : text.substring(slash);
            }
            path.append(text);
        }

        public Builder scheme(String scheme) {
            this.scheme = scheme;
            return this;
        }

        public Builder authority(String authority) {
            this.authority = authority;
            return this;
        }

        public Builder encodedAuthority(String authority) {
            this.authority = authority;
            return this;
        }

        public Builder path(String path) {
            this.path = new StringBuilder(path == null ? "" : path);
            return this;
        }

        public Builder encodedPath(String path) {
            return path(path);
        }

        public Builder appendPath(String segment) {
            if (path.length() == 0 || path.charAt(path.length() - 1) != '/') {
                path.append('/');
            }
            path.append(segment);
            return this;
        }

        public Builder appendEncodedPath(String segment) {
            return appendPath(segment);
        }

        public Builder query(String query) {
            this.query = new StringBuilder(query == null ? "" : query);
            return this;
        }

        public Builder encodedQuery(String query) {
            return query(query);
        }

        public Builder clearQuery() {
            query = new StringBuilder();
            return this;
        }

        public Builder appendQueryParameter(String key, String value) {
            if (query.length() > 0) {
                query.append('&');
            }
            query.append(encode(key)).append('=').append(encode(value));
            return this;
        }

        public Builder fragment(String fragment) {
            this.fragment = fragment;
            return this;
        }

        public Builder encodedFragment(String fragment) {
            this.fragment = fragment;
            return this;
        }

        public Uri build() {
            StringBuilder out = new StringBuilder();
            if (scheme != null) {
                out.append(scheme).append(':');
            }
            if (authority != null) {
                out.append("//").append(authority);
                if (path.length() > 0 && path.charAt(0) != '/') {
                    out.append('/');
                }
            }
            out.append(path);
            if (query.length() > 0) {
                out.append('?').append(query);
            }
            if (fragment != null) {
                out.append('#').append(fragment);
            }
            return new Uri(out.toString());
        }

        @Override
        public String toString() {
            return build().toString();
        }
    }

    /** 경로를 "/"로 나눈 조각들 (%XX는 풀어서). */
    public java.util.List<String> getPathSegments() {
        java.util.ArrayList<String> out = new java.util.ArrayList<String>();
        String path = getEncodedPath();
        if (path != null) {
            String[] pieces = path.split("/");
            for (int i = 0; i < pieces.length; i++) {
                if (pieces[i].length() > 0) {
                    out.add(decode(pieces[i]));
                }
            }
        }
        return out;
    }

    /** %XX를 풀지 않은 경로. */
    public String getEncodedPath() {
        String whole = toString();
        int from = whole.indexOf(':');
        if (from < 0) {
            return null;
        }
        from++;
        if (whole.startsWith("//", from)) {
            from = whole.indexOf('/', from + 2);
            if (from < 0) {
                return "";
            }
        } else if (from >= whole.length() || whole.charAt(from) != '/') {
            return null;
        }
        int end = whole.length();
        int mark = whole.indexOf('?', from);
        if (mark >= 0) {
            end = mark;
        }
        mark = whole.indexOf('#', from);
        if (mark >= 0 && mark < end) {
            end = mark;
        }
        return whole.substring(from, end);
    }

    /** "종류:내용#조각" 꼴의 주소를 만든다 (mailto: 등). */
    public static Uri fromParts(String scheme, String ssp, String fragment) {
        if (scheme == null || ssp == null) {
            throw new NullPointerException(scheme == null ? "scheme" : "ssp");
        }
        String text = scheme + ":" + encode(ssp, "@:/");
        if (fragment != null) {
            text += "#" + encode(fragment);
        }
        return parse(text);
    }

    /** %XX(UTF-8)를 글자로 되돌린다. 틀린 곳은 그대로 둔다. */
    public static String decode(String text) {
        if (text == null) {
            return null;
        }
        if (text.indexOf('%') < 0) {
            return text;
        }
        java.io.ByteArrayOutputStream bytes = new java.io.ByteArrayOutputStream();
        StringBuilder out = new StringBuilder();
        int i = 0;
        while (i < text.length()) {
            char c = text.charAt(i);
            if (c == '%' && i + 2 < text.length() && hex(text.charAt(i + 1)) >= 0
                    && hex(text.charAt(i + 2)) >= 0) {
                bytes.write(hex(text.charAt(i + 1)) * 16 + hex(text.charAt(i + 2)));
                i += 3;
                continue;
            }
            flush(bytes, out);
            out.append(c);
            i++;
        }
        flush(bytes, out);
        return out.toString();
    }

    private static int hex(char c) {
        if (c >= '0' && c <= '9') {
            return c - '0';
        }
        if (c >= 'a' && c <= 'f') {
            return c - 'a' + 10;
        }
        if (c >= 'A' && c <= 'F') {
            return c - 'A' + 10;
        }
        return -1;
    }

    private static void flush(java.io.ByteArrayOutputStream bytes, StringBuilder out) {
        if (bytes.size() > 0) {
            try {
                out.append(new String(bytes.toByteArray(), "UTF-8"));
            } catch (java.io.UnsupportedEncodingException impossible) {
                // UTF-8은 언제나 있다.
            }
            bytes.reset();
        }
    }

    /** encode와 같되 `allow`의 글자들은 그대로 둔다. */
    public static String encode(String text, String allow) {
        if (text == null) {
            return null;
        }
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < text.length(); i++) {
            String one = text.substring(i, i + 1);
            if (allow != null && allow.indexOf(one) >= 0) {
                out.append(one);
            } else if (Character.isHighSurrogate(text.charAt(i)) && i + 1 < text.length()) {
                out.append(encode(text.substring(i, i + 2)));
                i++;
            } else {
                out.append(encode(one));
            }
        }
        return out.toString();
    }

    /** 글자와 숫자, "-_.~" 말고는 %XX(UTF-8)로 바꾼다. */
    public static String encode(String text) {
        if (text == null) {
            return null;
        }
        StringBuilder out = new StringBuilder();
        byte[] bytes;
        try {
            bytes = text.getBytes("UTF-8");
        } catch (java.io.UnsupportedEncodingException impossible) {
            return text;
        }
        for (byte b : bytes) {
            int c = b & 0xff;
            if ((c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || (c >= '0' && c <= '9')
                    || c == '-' || c == '_' || c == '.' || c == '~') {
                out.append((char) c);
            } else {
                out.append('%').append("0123456789ABCDEF".charAt(c >> 4))
                        .append("0123456789ABCDEF".charAt(c & 15));
            }
        }
        return out.toString();
    }
}
