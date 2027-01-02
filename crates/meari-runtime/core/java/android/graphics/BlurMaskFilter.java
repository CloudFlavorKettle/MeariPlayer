/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 가장자리를 흐리게 하는 거르개. 메아리는 흐리게 하지 못해서 기억만 한다. */
public class BlurMaskFilter extends MaskFilter {
    public enum Blur {
        NORMAL, SOLID, OUTER, INNER
    }

    private final float radius;
    private final Blur style;

    public BlurMaskFilter(float radius, Blur style) {
        if (radius <= 0) {
            throw new IllegalArgumentException("radius must be > 0");
        }
        this.radius = radius;
        this.style = style;
    }
}
