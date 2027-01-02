/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text;

/**
 * 글자도 꾸밈도 바꿀 수 있는 글. 글자를 넣고 지우면 꾸밈의 자리가 따라 움직인다.
 * 폰과 다른 점: 꾸밈을 붙인 방식(끝에 넣은 글을 품을지)은 기억만 하고, 넣는 자리에 닿은
 * 꾸밈은 넣은 글을 품지 않는다. 글이 바뀌는 것을 지켜보는 꾸밈(TextWatcher, SpanWatcher)과
 * 글자 거르개(InputFilter)는 부르지 않는다.
 */
public class SpannableStringBuilder implements Editable, Spannable, Appendable, CharSequence {
    private final StringBuilder text = new StringBuilder();
    private final SpanTable spans = new SpanTable();

    public SpannableStringBuilder() {
    }

    public SpannableStringBuilder(CharSequence text) {
        this(text, 0, text.length());
    }

    public SpannableStringBuilder(CharSequence text, int start, int end) {
        this.text.append(text, start, end);
        spans.copyFrom(text, start, end, 0);
    }

    public static SpannableStringBuilder valueOf(CharSequence source) {
        if (source instanceof SpannableStringBuilder) {
            return (SpannableStringBuilder) source;
        }
        return new SpannableStringBuilder(source);
    }

    @Override
    public int length() {
        return text.length();
    }

    @Override
    public char charAt(int index) {
        return text.charAt(index);
    }

    @Override
    public CharSequence subSequence(int start, int end) {
        return new SpannableStringBuilder(this, start, end);
    }

    @Override
    public String toString() {
        return text.toString();
    }

    public void getChars(int start, int end, char[] dest, int destOffset) {
        text.getChars(start, end, dest, destOffset);
    }

    @Override
    public SpannableStringBuilder replace(int start, int end, CharSequence source, int from,
            int to) {
        if (end < start || start < 0 || end > text.length()) {
            throw new IndexOutOfBoundsException("replace (" + start + " ... " + end
                    + ") with length " + text.length());
        }
        String added = source.toString().substring(from, to);
        text.replace(start, end, added);
        spans.replaced(start, end, added.length());
        spans.copyFrom(source, from, to, start);
        return this;
    }

    @Override
    public SpannableStringBuilder replace(int start, int end, CharSequence source) {
        return replace(start, end, source, 0, source.length());
    }

    @Override
    public SpannableStringBuilder insert(int where, CharSequence source, int start, int end) {
        return replace(where, where, source, start, end);
    }

    @Override
    public SpannableStringBuilder insert(int where, CharSequence source) {
        return replace(where, where, source, 0, source.length());
    }

    @Override
    public SpannableStringBuilder delete(int start, int end) {
        return replace(start, end, "", 0, 0);
    }

    @Override
    public SpannableStringBuilder append(CharSequence source) {
        if (source == null) {
            source = "null";
        }
        int length = text.length();
        return replace(length, length, source, 0, source.length());
    }

    @Override
    public SpannableStringBuilder append(CharSequence source, int start, int end) {
        int length = text.length();
        return replace(length, length, source, start, end);
    }

    @Override
    public SpannableStringBuilder append(char letter) {
        return append(String.valueOf(letter));
    }

    /** 글을 덧붙이고 그 글에 꾸밈 하나를 붙인다. */
    public SpannableStringBuilder append(CharSequence source, Object what, int flags) {
        int start = text.length();
        append(source);
        setSpan(what, start, text.length(), flags);
        return this;
    }

    @Override
    public void clear() {
        replace(0, text.length(), "", 0, 0);
    }

    @Override
    public void clearSpans() {
        spans.clear();
    }

    @Override
    public void setSpan(Object what, int start, int end, int flags) {
        SpanTable.check(start, end, text.length());
        spans.set(what, start, end, flags);
    }

    @Override
    public void removeSpan(Object what) {
        spans.remove(what);
    }

    @Override
    public void setFilters(InputFilter[] filters) {
        this.filters = filters;
    }

    @Override
    public InputFilter[] getFilters() {
        return filters;
    }

    private InputFilter[] filters = new InputFilter[0];

    @Override
    public <T> T[] getSpans(int start, int end, Class<T> type) {
        return spans.get(start, end, type);
    }

    @Override
    public int getSpanStart(Object tag) {
        return spans.start(tag);
    }

    @Override
    public int getSpanEnd(Object tag) {
        return spans.end(tag);
    }

    @Override
    public int getSpanFlags(Object tag) {
        return spans.flags(tag);
    }

    @Override
    public int nextSpanTransition(int start, int limit, Class type) {
        return spans.nextTransition(start, limit, type);
    }
}
