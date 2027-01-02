/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.animation;

/**
 * 굽은 선으로 적은 빠르기 곡선: (0,0)에서 (1,1)까지 가는 굽은 선에서, 가로가 t인 곳의 세로.
 * 조절점 둘(3차)이나 하나(2차)로 만든 것만 있다. 경로(Path)로 만든 것은 고르게 간다.
 */
public class PathInterpolator implements Interpolator {
    private final float x1;
    private final float y1;
    private final float x2;
    private final float y2;
    private final boolean linear;

    public PathInterpolator(float controlX, float controlY) {
        // 2차 굽은 선을 같은 모양의 3차로 옮긴다.
        this(controlX * 2f / 3f, controlY * 2f / 3f,
                1f + (controlX - 1f) * 2f / 3f, 1f + (controlY - 1f) * 2f / 3f);
    }

    public PathInterpolator(float controlX1, float controlY1, float controlX2, float controlY2) {
        x1 = controlX1;
        y1 = controlY1;
        x2 = controlX2;
        y2 = controlY2;
        linear = false;
    }

    public PathInterpolator(android.graphics.Path path) {
        x1 = 0;
        y1 = 0;
        x2 = 1;
        y2 = 1;
        linear = true;
        dev.meari.android.Host.notice("PathInterpolator(Path) (고르게 갑니다)");
    }

    private static float curve(float a, float b, float s) {
        float r = 1f - s;
        return 3f * r * r * s * a + 3f * r * s * s * b + s * s * s;
    }

    public float getInterpolation(float t) {
        if (linear || t <= 0f) {
            return linear ? t : 0f;
        }
        if (t >= 1f) {
            return 1f;
        }
        // 가로가 t가 되는 곳을 반씩 좁혀 찾는다 (가로는 늘기만 한다).
        float low = 0f;
        float high = 1f;
        for (int i = 0; i < 24; i++) {
            float middle = (low + high) / 2f;
            if (curve(x1, x2, middle) < t) {
                low = middle;
            } else {
                high = middle;
            }
        }
        return curve(y1, y2, (low + high) / 2f);
    }
}
