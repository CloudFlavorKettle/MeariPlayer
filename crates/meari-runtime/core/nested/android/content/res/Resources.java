/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 *
 * 바깥 클래스는 런타임이 Rust로 구현한다. 이 파일에서는 안쪽 클래스들만 core.dex에
 * 들어가고, 바깥 클래스는 컴파일을 위한 빈 껍데기다.
 */
package android.content.res;

public class Resources {
    /**
     * 테마: 앱 전체에 걸리는 꾸밈 값들. 메아리는 테마에 적힌 값들을 아직 쓰지 않아서,
     * 무엇을 물어도 "그런 값은 없다"고 답한다.
     */
    public final class Theme {
        public Theme() {
        }

        public boolean resolveAttribute(int resid, android.util.TypedValue outValue,
                boolean resolveRefs) {
            return false;
        }

        public void applyStyle(int resId, boolean force) {
        }
    }
}
