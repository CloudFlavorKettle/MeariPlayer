/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 색을 행렬로 바꾸는 거르개. 메아리는 기억만 한다 (그릴 때 색을 바꾸지 않는다). */
public class ColorMatrixColorFilter extends ColorFilter {
    private final ColorMatrix matrix = new ColorMatrix();

    public ColorMatrixColorFilter(ColorMatrix matrix) {
        this.matrix.set(matrix);
    }

    public ColorMatrixColorFilter(float[] array) {
        if (array.length < 20) {
            throw new ArrayIndexOutOfBoundsException();
        }
        this.matrix.set(array);
    }

    public void getColorMatrix(ColorMatrix out) {
        out.set(matrix);
    }
}
