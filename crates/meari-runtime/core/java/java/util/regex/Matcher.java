/*
 * 메아리 플레이어가 직접 쓴 파일. 공개된 API 설명에 맞춰 썼다.
 */
package java.util.regex;

/**
 * 글 하나에서 정규식이 맞는 곳을 차례로 찾는다.
 *
 * 처음 find()를 부를 때 런타임이 맞는 곳을 한꺼번에 모두 찾아 두고, 그 뒤로는 하나씩
 * 꺼내 준다. 찾을 범위를 좁히는 것(region)과 hitEnd 등은 없다.
 */
public final class Matcher implements MatchResult {
    private static final int[] NONE = new int[0];

    private Pattern pattern;
    private String input;
    /** 한 번 찾은 것이 차지하는 칸 수: (묶음 수 + 1) × 2. */
    private int width;
    /** 미리 찾아 둔 것들. 아직 찾지 않았으면 null. */
    private int[] all;
    /** all에서 다음에 꺼낼 자리. */
    private int next;
    /** 미리 찾기를 시작할 글자 자리. */
    private int resume;
    /** 지금 보고 있는 것: 자리들이 든 배열과 그 안의 시작 칸. 없으면 null. */
    private int[] current;
    private int base;
    /** appendReplacement가 글을 어디까지 옮겼는가. */
    private int appended;

    Matcher(Pattern pattern, CharSequence input) {
        this.pattern = pattern;
        this.input = input.toString();
        this.width = (pattern.groupCount() + 1) * 2;
    }

    public Pattern pattern() {
        return pattern;
    }

    public Matcher usePattern(Pattern newPattern) {
        if (newPattern == null) {
            throw new IllegalArgumentException("pattern == null");
        }
        int from = current == null ? resume : end();
        pattern = newPattern;
        width = (newPattern.groupCount() + 1) * 2;
        all = null;
        current = null;
        resume = from;
        return this;
    }

    public Matcher reset() {
        all = null;
        next = 0;
        resume = 0;
        current = null;
        appended = 0;
        return this;
    }

    public Matcher reset(CharSequence newInput) {
        input = newInput.toString();
        return reset();
    }

    public boolean find() {
        if (all == null) {
            all = resume > input.length() ? NONE : pattern.scan(input, resume, 1);
            next = 0;
        }
        if (next >= all.length) {
            current = null;
            return false;
        }
        current = all;
        base = next;
        next += width;
        return true;
    }

    public boolean find(int start) {
        if (start < 0 || start > input.length()) {
            throw new IndexOutOfBoundsException("start=" + start + "; length=" + input.length());
        }
        reset();
        resume = start;
        return find();
    }

    /** 글 전체가 정규식에 맞는가. */
    public boolean matches() {
        return single(2);
    }

    /** 글의 앞머리가 정규식에 맞는가. */
    public boolean lookingAt() {
        return single(3);
    }

    private boolean single(int mode) {
        current = pattern.scan(input, 0, mode);
        base = 0;
        all = null;
        if (current == null) {
            resume = 0;
            return false;
        }
        // 이어서 find()를 부르면 이 뒤부터 찾는다.
        resume = current[1] == current[0] ? current[1] + 1 : current[1];
        return true;
    }

    private int slot(int group) {
        if (current == null) {
            throw new IllegalStateException("No successful match so far");
        }
        if (group < 0 || group * 2 >= width) {
            throw new IndexOutOfBoundsException("No group " + group);
        }
        return base + group * 2;
    }

    public int start() {
        return start(0);
    }

    public int start(int group) {
        return current[slot(group)];
    }

    public int end() {
        return end(0);
    }

    public int end(int group) {
        return current[slot(group) + 1];
    }

    public String group() {
        return group(0);
    }

    public String group(int group) {
        int at = slot(group);
        return current[at] < 0 ? null : input.substring(current[at], current[at + 1]);
    }

    public String group(String name) {
        if (name == null) {
            throw new NullPointerException("name == null");
        }
        int group = pattern.groupIndex(name);
        if (group < 0) {
            throw new IllegalArgumentException("No group with name <" + name + ">");
        }
        return group(group);
    }

    public int groupCount() {
        return width / 2 - 1;
    }

    public MatchResult toMatchResult() {
        if (current == null) {
            throw new IllegalStateException("No successful match so far");
        }
        Matcher copy = new Matcher(pattern, input);
        copy.current = new int[width];
        System.arraycopy(current, base, copy.current, 0, width);
        copy.base = 0;
        return copy;
    }

    /** 바꿀 글에서 특별한 뜻을 갖는 글자(\ 와 $)를 글자 그대로로 만든다. */
    public static String quoteReplacement(String text) {
        StringBuilder out = new StringBuilder(text.length());
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            if (c == '\\' || c == '$') {
                out.append('\\');
            }
            out.append(c);
        }
        return out.toString();
    }

    /** 바꿀 글을 풀어 쓴다: $1·${이름}은 묶음의 글자로, \x는 x 그대로. */
    private void expand(StringBuilder out, String replacement) {
        int length = replacement.length();
        for (int i = 0; i < length; i++) {
            char c = replacement.charAt(i);
            if (c == '\\') {
                if (++i >= length) {
                    throw new IllegalArgumentException("character to be escaped is missing");
                }
                out.append(replacement.charAt(i));
            } else if (c == '$') {
                if (++i >= length) {
                    throw new IllegalArgumentException("Illegal group reference: group index is missing");
                }
                String found;
                if (replacement.charAt(i) == '{') {
                    int close = replacement.indexOf('}', i);
                    if (close < 0) {
                        throw new IllegalArgumentException("named capturing group is missing trailing '}'");
                    }
                    found = group(replacement.substring(i + 1, close));
                    i = close;
                } else {
                    int number = replacement.charAt(i) - '0';
                    if (number < 0 || number > 9) {
                        throw new IllegalArgumentException("Illegal group reference");
                    }
                    if (number > groupCount()) {
                        throw new IndexOutOfBoundsException("No group " + number);
                    }
                    // 숫자가 더 이어지면, 그런 번호의 묶음이 있는 동안 이어 읽는다.
                    while (i + 1 < length) {
                        int digit = replacement.charAt(i + 1) - '0';
                        if (digit < 0 || digit > 9 || number * 10 + digit > groupCount()) {
                            break;
                        }
                        number = number * 10 + digit;
                        i++;
                    }
                    found = group(number);
                }
                if (found != null) {
                    out.append(found);
                }
            } else {
                out.append(c);
            }
        }
    }

    public Matcher appendReplacement(StringBuffer buffer, String replacement) {
        StringBuilder out = new StringBuilder();
        out.append(input, appended, start());
        expand(out, replacement);
        buffer.append(out.toString());
        appended = end();
        return this;
    }

    public StringBuffer appendTail(StringBuffer buffer) {
        buffer.append(input.substring(appended));
        return buffer;
    }

    public String replaceAll(String replacement) {
        reset();
        StringBuilder out = new StringBuilder();
        int from = 0;
        while (find()) {
            out.append(input, from, start());
            expand(out, replacement);
            from = end();
        }
        return out.append(input, from, input.length()).toString();
    }

    public String replaceFirst(String replacement) {
        reset();
        if (!find()) {
            return input;
        }
        StringBuilder out = new StringBuilder();
        out.append(input, 0, start());
        expand(out, replacement);
        return out.append(input, end(), input.length()).toString();
    }

    @Override
    public String toString() {
        return "java.util.regex.Matcher[pattern=" + pattern + "]";
    }
}
