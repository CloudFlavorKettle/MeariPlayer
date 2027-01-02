/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 색을 곱하고 더하는 거르개. 메아리는 아직 색을 거르지 않는다: 값만 기억한다. */
public class LightingColorFilter extends ColorFilter {
    private final int mul;
    private final int add;

    public LightingColorFilter(int mul, int add) {
        this.mul = mul;
        this.add = add;
    }

    public int getColorMultiply() {
        return mul;
    }

    public int getColorAdd() {
        return add;
    }
}
