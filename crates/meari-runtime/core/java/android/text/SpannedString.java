/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text;

/** 글자도 꾸밈도 바뀌지 않는 글. */
public final class SpannedString implements Spanned, CharSequence {
    private final String text;
    private final SpanTable spans = new SpanTable();

    public SpannedString(CharSequence source) {
        text = source.toString();
        spans.copyFrom(source, 0, text.length(), 0);
    }

    private SpannedString(CharSequence source, int start, int end) {
        text = source.toString().substring(start, end);
        spans.copyFrom(source, start, end, 0);
    }

    public static SpannedString valueOf(CharSequence source) {
        if (source instanceof SpannedString) {
            return (SpannedString) source;
        }
        return new SpannedString(source);
    }

    @Override
    public CharSequence subSequence(int start, int end) {
        return new SpannedString(this, start, end);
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
