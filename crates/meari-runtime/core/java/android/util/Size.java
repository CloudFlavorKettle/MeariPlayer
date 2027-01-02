/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.util;

/** 너비와 높이 한 쌍. */
public final class Size {
    private final int width;
    private final int height;

    public Size(int width, int height) {
        this.width = width;
        this.height = height;
    }

    public int getWidth() {
        return width;
    }

    public int getHeight() {
        return height;
    }

    @Override
    public boolean equals(Object obj) {
        return obj instanceof Size && ((Size) obj).width == width
                && ((Size) obj).height == height;
    }

    @Override
    public int hashCode() {
        return (int) (height * 31 + width);
    }

    @Override
    public String toString() {
        return width + "x" + height;
    }
}
