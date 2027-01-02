/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text;

/**
 * 입력창에 들어오는 글자를 거르는 것. 메아리의 입력창은 이것을 부르지 않는다: 글자 수
 * 한도(LengthFilter)만 입력창의 한도로 옮겨 준다.
 */
public interface InputFilter {
    CharSequence filter(CharSequence source, int start, int end, Spanned dest, int dstart,
            int dend);

    /** 모두 대문자로 바꾼다. */
    public static class AllCaps implements InputFilter {
        public AllCaps() {
        }

        @Override
        public CharSequence filter(CharSequence source, int start, int end, Spanned dest,
                int dstart, int dend) {
            String part = source.subSequence(start, end).toString();
            String upper = part.toUpperCase();
            return upper.equals(part) ? null : upper;
        }
    }

    /** 글자 수 한도. */
    public static class LengthFilter implements InputFilter {
        private final int max;

        public LengthFilter(int max) {
            this.max = max;
        }

        public int getMax() {
            return max;
        }

        @Override
        public CharSequence filter(CharSequence source, int start, int end, Spanned dest,
                int dstart, int dend) {
            int keep = max - (dest.length() - (dend - dstart));
            if (keep <= 0) {
                return "";
            }
            if (keep >= end - start) {
                return null;
            }
            return source.subSequence(start, start + keep);
        }
    }
}
