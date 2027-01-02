/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 한 점에서 다른 점으로 곧게 흐르는 색. */
public class LinearGradient extends Shader {
    public LinearGradient(float x0, float y0, float x1, float y1, int[] colors,
            float[] positions, TileMode tile) {
        gradient(1, new float[] {x0, y0, x1, y1}, colors, positions, tile);
    }

    public LinearGradient(float x0, float y0, float x1, float y1, int color0, int color1,
            TileMode tile) {
        gradient(1, new float[] {x0, y0, x1, y1}, new int[] {color0, color1}, null, tile);
    }
}
