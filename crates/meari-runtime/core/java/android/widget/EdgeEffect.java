/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

/** 끝까지 밀었을 때 가장자리에 비치는 빛. 메아리는 그리지 않는다. */
public class EdgeEffect {
    public EdgeEffect(android.content.Context context) {
    }

    public EdgeEffect(android.content.Context context, android.util.AttributeSet attrs) {
    }

    public void setSize(int width, int height) {
    }

    public boolean isFinished() {
        return true;
    }

    public void finish() {
    }

    public void onPull(float deltaDistance) {
    }

    public void onPull(float deltaDistance, float displacement) {
    }

    public float onPullDistance(float deltaDistance, float displacement) {
        return 0f;
    }

    public float getDistance() {
        return 0f;
    }

    public void onRelease() {
    }

    public void onAbsorb(int velocity) {
    }

    public void setColor(int color) {
    }

    public int getColor() {
        return 0;
    }

    public boolean draw(android.graphics.Canvas canvas) {
        return false;
    }

    public int getMaxHeight() {
        return 0;
    }
}
