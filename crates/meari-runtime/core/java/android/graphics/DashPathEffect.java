/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 선을 꾸미는 효과 하나. 메아리는 기억만 하고 그리지 않는다. */
public class DashPathEffect extends PathEffect {
    public DashPathEffect(float[] intervals, float phase) {
        if (intervals.length < 2) {
            throw new ArrayIndexOutOfBoundsException();
        }
    }
}
