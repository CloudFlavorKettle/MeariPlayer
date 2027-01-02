/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text;

/** 글자는 바뀌지 않고 꾸밈만 붙였다 뗐다 할 수 있는 글. */
public class SpannableString implements Spannable, CharSequence {
    private final String text;
    private final SpanTable spans = new SpanTable();

    public SpannableString(CharSequence source) {
        text = source.toString();
        spans.copyFrom(source, 0, text.length(), 0);
    }

    private SpannableString(CharSequence source, int start, int end) {
        text = source.toString().substring(start, end);
        spans.copyFrom(source, start, end, 0);
    }

    public static SpannableString valueOf(CharSequence source) {
        if (source instanceof SpannableString) {
            return (SpannableString) source;
        }
        return new SpannableString(source);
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
    public CharSequence subSequence(int start, int end) {
        return new SpannableString(this, start, end);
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
    public String toString() {
        return text;
    }

    public void getChars(int start, int end, char[] dest, int destOffset) {
        text.getChars(start, end, dest, destOffset);
    }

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
