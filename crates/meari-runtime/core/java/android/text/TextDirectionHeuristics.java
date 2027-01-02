/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text;

/** 글의 방향을 정하는 방법들. 메아리는 왼쪽에서 오른쪽으로만 쓴다: RTL만 "그렇다"고 답한다. */
public class TextDirectionHeuristics {
    private static final class Fixed implements TextDirectionHeuristic {
        private final boolean rtl;

        Fixed(boolean rtl) {
            this.rtl = rtl;
        }

        @Override
        public boolean isRtl(char[] array, int start, int count) {
            return rtl;
        }

        @Override
        public boolean isRtl(CharSequence cs, int start, int count) {
            return rtl;
        }
    }

    public static final TextDirectionHeuristic LTR = new Fixed(false);
    public static final TextDirectionHeuristic RTL = new Fixed(true);
    public static final TextDirectionHeuristic FIRSTSTRONG_LTR = new Fixed(false);
    public static final TextDirectionHeuristic FIRSTSTRONG_RTL = new Fixed(false);
    public static final TextDirectionHeuristic ANYRTL_LTR = new Fixed(false);
    public static final TextDirectionHeuristic LOCALE = new Fixed(false);
}
