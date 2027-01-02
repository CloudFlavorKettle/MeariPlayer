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
