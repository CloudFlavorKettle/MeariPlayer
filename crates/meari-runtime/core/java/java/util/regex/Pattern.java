/*
 * 메아리 플레이어가 직접 쓴 파일. 공개된 API 설명에 맞춰 썼다.
 * 찾는 일은 런타임(Rust)이 한다: 여기서는 번호로 정규식을 가리킨다.
 */
package java.util.regex;

import java.io.Serializable;
import java.util.ArrayList;

/** 풀어 둔 정규식. */
public final class Pattern implements Serializable {
    private static final long serialVersionUID = 5073258162644648461L;

    public static final int UNIX_LINES = 0x01;
    public static final int CASE_INSENSITIVE = 0x02;
    public static final int COMMENTS = 0x04;
    public static final int MULTILINE = 0x08;
    public static final int LITERAL = 0x10;
    public static final int DOTALL = 0x20;
    public static final int UNICODE_CASE = 0x40;
    public static final int CANON_EQ = 0x80;

    private final String pattern;
    private final int flags;
    /** 런타임이 이 정규식에 붙인 번호. 저장했다 되살린 객체에서는 다시 받는다. */
    private transient int handle = -1;

    private Pattern(String pattern, int flags) {
        this.pattern = pattern;
        this.flags = flags;
        this.handle = compile0(pattern, flags);
    }

    public static Pattern compile(String regex) {
        return new Pattern(regex, 0);
    }

    public static Pattern compile(String regex, int flags) {
        return new Pattern(regex, flags);
    }

    public String pattern() {
        return pattern;
    }

    public int flags() {
        return flags;
    }

    @Override
    public String toString() {
        return pattern;
    }

    public Matcher matcher(CharSequence input) {
        return new Matcher(this, input);
    }

    public static boolean matches(String regex, CharSequence input) {
        return compile(regex).matcher(input).matches();
    }

    public String[] split(CharSequence input) {
        return split(input, 0);
    }

    /**
     * 정규식이 맞는 곳마다 글을 나눈다. limit이 양수면 그 수까지만 나누고, 0이면 끝의 빈
     * 조각들을 버리고, 음수면 모두 남긴다. 글의 맨 앞에서 빈 것이 맞아도 빈 조각을 만들지
     * 않는다.
     */
    public String[] split(CharSequence input, int limit) {
        String text = input.toString();
        ArrayList<String> parts = new ArrayList<String>();
        Matcher matcher = matcher(text);
        int from = 0;
        while (matcher.find()) {
            if (limit > 0 && parts.size() >= limit - 1) {
                break;
            }
            if (matcher.end() == 0) {
                continue;
            }
            parts.add(text.substring(from, matcher.start()));
            from = matcher.end();
        }
        if (from == 0 && parts.isEmpty()) {
            return new String[] {text};
        }
        parts.add(text.substring(from));
        int size = parts.size();
        if (limit == 0) {
            while (size > 0 && parts.get(size - 1).length() == 0) {
                size--;
            }
        }
        return parts.subList(0, size).toArray(new String[size]);
    }

    /** 글자 그대로를 뜻하는 정규식으로 바꾼다. */
    public static String quote(String text) {
        StringBuilder out = new StringBuilder("\\Q");
        int from = 0;
        int end;
        while ((end = text.indexOf("\\E", from)) >= 0) {
            out.append(text, from, end).append("\\E\\\\E\\Q");
            from = end + 2;
        }
        return out.append(text, from, text.length()).append("\\E").toString();
    }

    // String의 메서드들이 부르는 것.

    static String[] split(String regex, String input, int limit) {
        return compile(regex).split(input, limit);
    }

    static String replace(String input, String regex, String replacement, boolean all) {
        Matcher matcher = compile(regex).matcher(input);
        return all ? matcher.replaceAll(replacement) : matcher.replaceFirst(replacement);
    }

    // Matcher가 쓰는 것.

    int handle() {
        if (handle < 0) {
            handle = compile0(pattern, flags);
        }
        return handle;
    }

    int groupCount() {
        return groupCount0(handle());
    }

    int groupIndex(String name) {
        return groupIndex0(handle(), name);
    }

    int[] scan(String input, int from, int mode) {
        return scan0(handle(), input, from, mode);
    }

    private static native int compile0(String regex, int flags);

    private static native int groupCount0(int handle);

    private static native int groupIndex0(int handle, String name);

    private static native int[] scan0(int handle, String input, int from, int mode);
}
