/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 가운데를 돌며 흐르는 색 (오른쪽에서 시작해 시계 방향으로 한 바퀴). */
public class SweepGradient extends Shader {
    public SweepGradient(float cx, float cy, int[] colors, float[] positions) {
        gradient(3, new float[] {cx, cy}, colors, positions, TileMode.CLAMP);
    }

    public SweepGradient(float cx, float cy, int color0, int color1) {
        gradient(3, new float[] {cx, cy}, new int[] {color0, color1}, null, TileMode.CLAMP);
    }
}
