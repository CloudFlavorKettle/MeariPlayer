/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 색 하나를 섞는 방식으로 입히는 거르개. 그림을 그리는 Paint에 걸면 SRC_IN·SRC_ATOP만 따른다 (Paint.setColorFilter). */
public class PorterDuffColorFilter extends ColorFilter {
    private final int color;
    private final PorterDuff.Mode mode;

    public PorterDuffColorFilter(int color, PorterDuff.Mode mode) {
        this.color = color;
        this.mode = mode;
    }

    int color() {
        return color;
    }

    PorterDuff.Mode mode() {
        return mode;
    }

    public boolean equals(Object object) {
        if (!(object instanceof PorterDuffColorFilter)) {
            return false;
        }
        PorterDuffColorFilter other = (PorterDuffColorFilter) object;
        return color == other.color && mode == other.mode;
    }

    public int hashCode() {
        return 31 * (mode == null ? 0 : mode.hashCode()) + color;
    }
}
