/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.animation;

/** 두 값 사이의 값을 셈하는 것. */
public interface TypeEvaluator<T> {
    T evaluate(float fraction, T startValue, T endValue);
}
