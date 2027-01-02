/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 가운데에서 바깥으로 둥글게 흐르는 색. */
public class RadialGradient extends Shader {
    public RadialGradient(float centerX, float centerY, float radius, int[] colors,
            float[] stops, TileMode tileMode) {
        if (radius <= 0) {
            throw new IllegalArgumentException("radius must be > 0");
        }
        gradient(2, new float[] {centerX, centerY, radius}, colors, stops, tileMode);
    }

    public RadialGradient(float centerX, float centerY, float radius, int centerColor,
            int edgeColor, TileMode tileMode) {
        if (radius <= 0) {
            throw new IllegalArgumentException("radius must be > 0");
        }
        gradient(2, new float[] {centerX, centerY, radius}, new int[] {centerColor, edgeColor},
                null, tileMode);
    }
}
