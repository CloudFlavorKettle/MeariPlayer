/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 돋을새김처럼 보이게 하는 거르개. 메아리는 기억만 한다. */
public class EmbossMaskFilter extends MaskFilter {
    private final float[] direction;
    private final float ambient;
    private final float specular;
    private final float blurRadius;

    public EmbossMaskFilter(float[] direction, float ambient, float specular, float blurRadius) {
        if (direction == null || direction.length < 3) {
            throw new ArrayIndexOutOfBoundsException();
        }
        this.direction = direction;
        this.ambient = ambient;
        this.specular = specular;
        this.blurRadius = blurRadius;
    }
}
