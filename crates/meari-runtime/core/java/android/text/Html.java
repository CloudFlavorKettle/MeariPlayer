/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text;

import dev.meari.android.Host;

/**
 * HTML로 적힌 글을 보여 줄 글로 바꾼다. 메아리에는 글자 꾸미기가 없어서 꾸밈(굵게, 색, 링크)은
 * 버리고 글과 줄 나눔만 남긴다.
 */
public class Html {
    public static final int FROM_HTML_MODE_LEGACY = 0;
    public static final int FROM_HTML_MODE_COMPACT = 63;

    public interface ImageGetter {
        android.graphics.drawable.Drawable getDrawable(String source);
    }

    public interface TagHandler {
    }

    private Html() {
    }

    /** 꾸밈 없는 글. */
    private static final class Plain implements Spanned {
        private final String text;

        Plain(String text) {
            this.text = text;
        }

        public int length() {
            return text.length();
        }

        public char charAt(int index) {
            return text.charAt(index);
        }

        public CharSequence subSequence(int start, int end) {
            return new Plain(text.substring(start, end));
        }

        @Override
        public String toString() {
            return text;
        }

        @SuppressWarnings("unchecked")
        public <T> T[] getSpans(int start, int end, Class<T> type) {
            Class<?> element = type == null ? Object.class : type;
            return (T[]) java.lang.reflect.Array.newInstance(element, 0);
        }

        public int getSpanStart(Object tag) {
            return -1;
        }

        public int getSpanEnd(Object tag) {
            return -1;
        }

        public int getSpanFlags(Object tag) {
            return 0;
        }

        public int nextSpanTransition(int start, int limit, Class type) {
            return limit;
        }
    }

    public static Spanned fromHtml(String source) {
        // 돌아오는 것: 제목, 바탕색, 글자색, 그리고 덩어리마다 글 일곱 개 (둘째가 글).
        String[] parts = Host.parseHtml(source, false);
        StringBuilder out = new StringBuilder();
        for (int i = 3; i + 6 < parts.length; i += 7) {
            String text = parts[i + 1];
            if (text == null || text.length() == 0) {
                continue;
            }
            if (out.length() > 0) {
                out.append('\n');
            }
            out.append(text);
        }
        return new Plain(out.toString());
    }

    public static Spanned fromHtml(String source, int flags) {
        return fromHtml(source);
    }

    public static Spanned fromHtml(String source, ImageGetter imageGetter,
            TagHandler tagHandler) {
        return fromHtml(source);
    }

    public static String escapeHtml(CharSequence text) {
        return TextUtils.htmlEncode(text.toString());
    }

    public static String toHtml(Spanned text) {
        return TextUtils.htmlEncode(text.toString());
    }
}
