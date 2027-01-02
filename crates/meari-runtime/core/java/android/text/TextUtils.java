/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text;

/** 글자를 다루는 잔일들. 앱들이 자주 쓰는 것만 있다. */
public class TextUtils {
    /** 자리에 다 들어가지 않는 글을 어디서 줄일지. 메아리는 글을 줄여 쓰지 않는다. */
    public enum TruncateAt {
        START, MIDDLE, END, MARQUEE
    }

    public interface EllipsizeCallback {
        void ellipsized(int start, int end);
    }

    /**
     * 글이 너비를 넘으면 줄임표를 넣어 줄인다. 글자 너비는 어림값이다 (Paint.measureText). 어디를
     * 줄이라고 하든 끝을 줄인다.
     */
    public static CharSequence ellipsize(CharSequence text, android.text.TextPaint paint,
            float avail, TruncateAt where) {
        return ellipsize(text, paint, avail, where, false, null);
    }

    public static CharSequence ellipsize(CharSequence text, android.text.TextPaint paint,
            float avail, TruncateAt where, boolean preserveLength, EllipsizeCallback callback) {
        String all = text == null ? "" : text.toString();
        if (paint.measureText(all) <= avail) {
            if (callback != null) {
                callback.ellipsized(0, 0);
            }
            return text;
        }
        int keep = all.length();
        while (keep > 0 && paint.measureText(all.substring(0, keep) + "\u2026") > avail) {
            keep--;
        }
        if (callback != null) {
            callback.ellipsized(keep, all.length());
        }
        return all.substring(0, keep) + "\u2026";
    }

    /** HTML에서 뜻이 있는 글자(<, >, &, 따옴표)를 글자 그대로 보이게 바꾼다. */
    public static String htmlEncode(String s) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < s.length(); i++) {
            char c = s.charAt(i);
            switch (c) {
                case '<':
                    out.append("&lt;");
                    break;
                case '>':
                    out.append("&gt;");
                    break;
                case '&':
                    out.append("&amp;");
                    break;
                case '\'':
                    out.append("&#39;");
                    break;
                case '"':
                    out.append("&quot;");
                    break;
                default:
                    out.append(c);
            }
        }
        return out.toString();
    }

    private TextUtils() {
    }

    /** null이거나 빈 글인가. */
    /** 그 언어가 글을 쓰는 방향: 메아리는 언제나 왼쪽에서 오른쪽(0)이다. */
    public static int getLayoutDirectionFromLocale(java.util.Locale locale) {
        return 0;
    }

    public static boolean isEmpty(CharSequence text) {
        return text == null || text.length() == 0;
    }

    /** 두 글이 같은가 (둘 다 null이어도 같다). */
    public static boolean equals(CharSequence a, CharSequence b) {
        if (a == b) {
            return true;
        }
        if (a == null || b == null || a.length() != b.length()) {
            return false;
        }
        for (int i = 0; i < a.length(); i++) {
            if (a.charAt(i) != b.charAt(i)) {
                return false;
            }
        }
        return true;
    }

    /** 숫자로만 된 글인가. */
    /** 글을 구분하는 글로 나눈다 (정규식이 아니다). 빈 글은 빈 배열. */
    public static String[] split(String text, String expression) {
        if (text.length() == 0) {
            return new String[0];
        }
        java.util.ArrayList<String> parts = new java.util.ArrayList<String>();
        int from = 0;
        if (expression.length() == 0) {
            return new String[] {text};
        }
        while (true) {
            int at = text.indexOf(expression, from);
            if (at < 0) {
                break;
            }
            parts.add(text.substring(from, at));
            from = at + expression.length();
        }
        parts.add(text.substring(from));
        // 자바의 split처럼 끝의 빈 토막은 버린다.
        while (!parts.isEmpty() && parts.get(parts.size() - 1).length() == 0) {
            parts.remove(parts.size() - 1);
        }
        return parts.toArray(new String[parts.size()]);
    }

    public static String[] split(String text, java.util.regex.Pattern pattern) {
        return text.length() == 0 ? new String[0] : pattern.split(text, -1);
    }

    public static CharSequence concat(CharSequence... text) {
        StringBuilder out = new StringBuilder();
        for (int i = 0; i < text.length; i++) {
            out.append(text[i]);
        }
        return out.toString();
    }

    public static int indexOf(CharSequence s, char ch) {
        return s.toString().indexOf(ch);
    }

    public static int indexOf(CharSequence s, char ch, int start) {
        return s.toString().indexOf(ch, start);
    }

    public static int indexOf(CharSequence s, CharSequence needle) {
        return s.toString().indexOf(needle.toString());
    }

    public static int lastIndexOf(CharSequence s, char ch) {
        return s.toString().lastIndexOf(ch);
    }

    public static String substring(CharSequence source, int start, int end) {
        return source.toString().substring(start, end);
    }

    public static boolean isGraphic(CharSequence str) {
        for (int i = 0; i < str.length(); i++) {
            if (!Character.isWhitespace(str.charAt(i)) && !Character.isISOControl(str.charAt(i))) {
                return true;
            }
        }
        return false;
    }

    public static CharSequence stringOrSpannedString(CharSequence source) {
        return source;
    }

    public static boolean isDigitsOnly(CharSequence text) {
        for (int i = 0; i < text.length(); i++) {
            if (!Character.isDigit(text.charAt(i))) {
                return false;
            }
        }
        return true;
    }

    /** 앞뒤의 빈칸을 뺀 길이. */
    public static int getTrimmedLength(CharSequence text) {
        int start = 0;
        int end = text.length();
        while (start < end && text.charAt(start) <= ' ') {
            start++;
        }
        while (end > start && text.charAt(end - 1) <= ' ') {
            end--;
        }
        return end - start;
    }

    /** 여럿을 사이에 delimiter를 끼워 하나로 잇는다. */
    public static String join(CharSequence delimiter, Object[] tokens) {
        StringBuilder joined = new StringBuilder();
        for (int i = 0; i < tokens.length; i++) {
            if (i > 0) {
                joined.append(delimiter);
            }
            joined.append(tokens[i]);
        }
        return joined.toString();
    }

    public static String join(CharSequence delimiter, Iterable tokens) {
        StringBuilder joined = new StringBuilder();
        boolean first = true;
        for (Object token : tokens) {
            if (!first) {
                joined.append(delimiter);
            }
            first = false;
            joined.append(token);
        }
        return joined.toString();
    }
}
