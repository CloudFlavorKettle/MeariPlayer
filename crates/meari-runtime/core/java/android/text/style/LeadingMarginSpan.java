/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.style;

/** 문단의 들여 쓰기. 메아리는 들여 쓰지 않아서 기억만 한다. */
public interface LeadingMarginSpan extends ParagraphStyle {
    int getLeadingMargin(boolean first);

    public static class Standard implements LeadingMarginSpan {
        private final int first;
        private final int rest;

        public Standard(int first, int rest) {
            this.first = first;
            this.rest = rest;
        }

        public Standard(int every) {
            this(every, every);
        }

        @Override
        public int getLeadingMargin(boolean first) {
            return first ? this.first : rest;
        }
    }
}
