/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.animation;

/** 움직임의 빠르기를 정하는 것: 지난 시간의 비율(0~1)을 나아간 비율로 바꾼다. */
public interface TimeInterpolator {
    float getInterpolation(float input);
}
