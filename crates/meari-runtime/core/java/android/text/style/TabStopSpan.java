/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.style;

/** 탭 글자가 멈출 자리. 메아리는 탭 자리를 맞추지 않아서 기억만 한다. */
public interface TabStopSpan extends ParagraphStyle {
    int getTabStop();

    public static class Standard implements TabStopSpan {
        private final int offset;

        public Standard(int offset) {
            this.offset = offset;
        }

        @Override
        public int getTabStop() {
            return offset;
        }
    }
}
